use crate::db::Database;
use crate::models::{EmulatorProfile, Game};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub fn installed_flatpak_ids() -> HashSet<String> {
    let mut set = HashSet::new();
    if which::which("flatpak").is_err() {
        return set;
    }
    if let Ok(out) = Command::new("flatpak")
        .args(["list", "--app", "--columns=application"])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let id = line.trim();
                // Skip header lines (localized "ID de aplicación" / "Application ID")
                if !id.is_empty() && !id.contains(' ') && id.contains('.') {
                    set.insert(id.to_string());
                }
            }
        }
    }
    set
}

pub fn resolve_emulator_executable_with_flatpaks(
    emu: &EmulatorProfile,
    flatpaks: &HashSet<String>,
) -> Option<Vec<String>> {
    let mut candidates = Vec::with_capacity(1 + emu.alt_executables.len());
    candidates.push(emu.executable.as_str());
    for alt in &emu.alt_executables {
        candidates.push(alt.as_str());
    }

    for raw in candidates {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts = shlex::split(trimmed)?;
        if parts.is_empty() {
            continue;
        }
        if parts[0] == "flatpak" && parts.len() >= 3 && parts[1] == "run" {
            if flatpaks.contains(&parts[2]) {
                return Some(parts);
            }
        } else if Path::new(&parts[0]).is_file() || which::which(&parts[0]).is_ok() {
            return Some(parts);
        }
    }
    None
}

pub fn resolve_emulator_executable(emu: &EmulatorProfile) -> Option<Vec<String>> {
    let flatpaks = installed_flatpak_ids();
    resolve_emulator_executable_with_flatpaks(emu, &flatpaks)
}

#[derive(Clone, Default)]
pub struct RunningTracker {
    /// Active direct child processes (emulators, binaries, AppImages, scripts)
    active_pids: Arc<Mutex<HashMap<String, u32>>>,
    /// Cooldown guard for URI handoff launchers (Steam / Lutris / Heroic) + general anti-double-click
    launch_guards: Arc<Mutex<HashMap<String, Instant>>>,
}

impl RunningTracker {
    pub fn is_game_busy(&self, game_id: &str) -> bool {
        if let Ok(pids) = self.active_pids.lock() {
            if pids.contains_key(game_id) {
                return true;
            }
        }
        if let Ok(mut guards) = self.launch_guards.lock() {
            let now = Instant::now();
            guards.retain(|_, until| *until > now);
            if guards.contains_key(game_id) {
                return true;
            }
        }
        false
    }

    pub fn has_any_running(&self) -> bool {
        if let Ok(pids) = self.active_pids.lock() {
            if !pids.is_empty() {
                return true;
            }
        }
        if let Ok(mut guards) = self.launch_guards.lock() {
            let now = Instant::now();
            guards.retain(|_, until| *until > now);
            if !guards.is_empty() {
                return true;
            }
        }
        false
    }

    fn mark_started(&self, game_id: &str, pid: u32, is_uri_handoff: bool) {
        if let Ok(mut pids) = self.active_pids.lock() {
            pids.insert(game_id.to_string(), pid);
        }
        let guard_secs = if is_uri_handoff { 12 } else { 4 };
        if let Ok(mut guards) = self.launch_guards.lock() {
            guards.insert(
                game_id.to_string(),
                Instant::now() + Duration::from_secs(guard_secs),
            );
        }
    }

    fn mark_exited(&self, game_id: &str) {
        if let Ok(mut pids) = self.active_pids.lock() {
            pids.remove(game_id);
        }
    }
}

pub fn build_launch_command(
    game: &Game,
    emulator: Option<&EmulatorProfile>,
) -> Result<(Vec<String>, Option<String>), String> {
    let uri = game.launch_uri.trim();
    let workdir = if game.workdir.trim().is_empty() {
        None
    } else {
        Some(game.workdir.trim().to_string())
    };

    // 1. Steam
    if game.source == "steam" && !uri.is_empty() {
        if which::which("steam").is_ok() {
            return Ok((vec!["steam".into(), uri.into()], workdir));
        }
        if which::which("flatpak").is_ok() {
            return Ok((
                vec![
                    "flatpak".into(),
                    "run".into(),
                    "com.valvesoftware.Steam".into(),
                    uri.into(),
                ],
                workdir,
            ));
        }
        return Ok((vec!["xdg-open".into(), uri.into()], workdir));
    }

    // 2. Lutris
    if game.source == "lutris" && !uri.is_empty() {
        if which::which("lutris").is_ok() {
            return Ok((vec!["lutris".into(), uri.into()], workdir));
        }
        if which::which("flatpak").is_ok() {
            return Ok((
                vec![
                    "flatpak".into(),
                    "run".into(),
                    "net.lutris.Lutris".into(),
                    uri.into(),
                ],
                workdir,
            ));
        }
        return Ok((vec!["xdg-open".into(), uri.into()], workdir));
    }

    // 3. Generic URI (Heroic, custom schemes)
    if !uri.is_empty() && uri.contains("://") && game.executable.trim().is_empty() {
        return Ok((vec!["xdg-open".into(), uri.into()], workdir));
    }

    // 4. Emulator + ROM
    if game.source == "emulator" || (!game.rom_path.trim().is_empty() && emulator.is_some()) {
        let rom = game.rom_path.trim();
        if rom.is_empty() {
            return Err("Este juego de emulador no tiene ruta de ROM.".into());
        }
        let emu = emulator.ok_or_else(|| "Perfil de emulador no encontrado.".to_string())?;
        let mut cmd = resolve_emulator_executable(emu).unwrap_or_else(|| {
            shlex::split(emu.executable.trim()).unwrap_or_else(|| vec![emu.executable.trim().into()])
        });
        if cmd.is_empty() || cmd[0].is_empty() {
            return Err(format!("El emulador '{}' no tiene ejecutable configurado.", emu.name));
        }
        let template = if !game.args.trim().is_empty() {
            game.args.trim()
        } else if !emu.args_template.trim().is_empty() {
            emu.args_template.trim()
        } else {
            "\"{rom}\""
        };
        let is_flatpak = cmd.len() >= 3 && cmd[0] == "flatpak" && cmd[1] == "run";
        if is_flatpak {
            // Enable Flatpak --file-forwarding and wrap ROM path with @@ so the emulator
            // can boot ANY ROM directly from ANY drive/folder without manual Flatseal setup!
            cmd.insert(2, "--file-forwarding".into());
            let marker = "__GDISKS_ROM_PLACEHOLDER__";
            let rendered = template.replace("{rom}", marker);
            let parsed = shlex::split(&rendered).unwrap_or_else(|| vec![marker.into()]);
            for tok in parsed {
                if tok == marker {
                    cmd.push("@@".into());
                    cmd.push(rom.to_string());
                    cmd.push("@@".into());
                } else if tok.contains(marker) {
                    cmd.push(tok.replace(marker, rom));
                } else {
                    cmd.push(tok);
                }
            }
        } else {
            let rendered = template.replace("{rom}", rom);
            let extra = shlex::split(&rendered).unwrap_or_else(|| vec![rom.to_string()]);
            cmd.extend(extra);
        }
        let cwd = workdir.or_else(|| {
            Path::new(rom)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
        });
        return Ok((cmd, cwd));
    }

    // 5. Direct executable / AppImage / script / Wine
    let exe = game.executable.trim();
    if exe.is_empty() {
        return Err("Este juego no tiene ejecutable ni URI de lanzamiento.".into());
    }
    let mut cmd = shlex::split(exe).ok_or_else(|| "Error al parsear la línea del ejecutable.".to_string())?;
    if !game.args.trim().is_empty() {
        if let Some(extra) = shlex::split(game.args.trim()) {
            cmd.extend(extra);
        }
    }
    let cwd = workdir.or_else(|| {
        cmd.first()
            .filter(|p| Path::new(p).is_file())
            .and_then(|p| Path::new(p).parent())
            .map(|p| p.to_string_lossy().to_string())
    });
    Ok((cmd, cwd))
}

pub fn launch_game(
    db: &Database,
    game: &Game,
    tracker: &RunningTracker,
) -> Result<String, String> {
    if tracker.is_game_busy(&game.id) {
        return Err(format!(
            "'{}' YA SE ESTÁ EJECUTANDO O INICIANDO",
            game.name.to_uppercase()
        ));
    }

    let emu = if !game.emulator_id.is_empty() {
        db.get_emulator(&game.emulator_id).ok().flatten()
    } else {
        None
    };

    let (cmd, cwd) = build_launch_command(game, emu.as_ref())?;
    let mut process = Command::new(&cmd[0]);
    if cmd.len() > 1 {
        process.args(&cmd[1..]);
    }
    if let Some(dir) = cwd {
        if Path::new(&dir).is_dir() {
            process.current_dir(dir);
        }
    }
    for (k, v) in &game.env {
        if !k.is_empty() {
            process.env(k, v);
        }
    }
    process.stdout(Stdio::null()).stderr(Stdio::null());

    let mut child = process
        .spawn()
        .map_err(|e| format!("No se pudo lanzar '{}': {}", cmd[0], e))?;

    let is_uri_handoff = matches!(game.source.as_str(), "steam" | "lutris" | "heroic")
        || !game.launch_uri.trim().is_empty();
    tracker.mark_started(&game.id, child.id(), is_uri_handoff);

    let _ = db.record_launch(&game.id);

    let db_clone = db.clone();
    let tracker_clone = tracker.clone();
    let game_id = game.id.clone();
    let started = Instant::now();
    thread::spawn(move || {
        let _ = child.wait();
        tracker_clone.mark_exited(&game_id);
        let secs = started.elapsed().as_secs();
        if secs >= 5 {
            let _ = db_clone.add_play_time(&game_id, secs);
        }
    });

    Ok(cmd.join(" "))
}
