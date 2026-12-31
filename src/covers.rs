use crate::config::covers_dir;
use crate::models::CoverCandidate;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Sanitize a game name according to Libretro's thumbnail naming rule (`&*/:`<>?\|` -> `_`).
fn libretro_sanitize(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '&' | '*' | '/' | ':' | '`' | '<' | '>' | '?' | '\\' | '|' | '"' => '_',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Map OptiX emulator platform names to official Libretro Thumbnail CDN system directories.
pub fn libretro_systems_for_platform(platform: &str) -> &'static [&'static str] {
    let low = platform.to_ascii_lowercase();
    if low.contains("playstation 2") || low == "ps2" {
        &["Sony - PlayStation 2"]
    } else if low.contains("playstation 1") || low == "ps1" || low == "psx" {
        &["Sony - PlayStation"]
    } else if low.contains("playstation 3") || low == "ps3" {
        &["Sony - PlayStation 3"]
    } else if low.contains("portable") || low == "psp" {
        &["Sony - PlayStation Portable"]
    } else if low.contains("nintendo 64") || low == "n64" {
        &["Nintendo - Nintendo 64"]
    } else if low.contains("gamecube") || low.contains("wii") && !low.contains("wii u") {
        &["Nintendo - GameCube", "Nintendo - Wii"]
    } else if low.contains("wii u") {
        &["Nintendo - Wii U"]
    } else if low.contains("nintendo ds") || low == "nds" {
        &["Nintendo - Nintendo DS"]
    } else if low.contains("game boy advance") || low == "gba" {
        &["Nintendo - Game Boy Advance", "Nintendo - Game Boy Color", "Nintendo - Game Boy"]
    } else if low.contains("3ds") {
        &["Nintendo - Nintendo 3DS"]
    } else if low.contains("switch") {
        &["Nintendo - Nintendo Switch"]
    } else if low.contains("original xbox") {
        &["Microsoft - Xbox"]
    } else if low.contains("xbox 360") {
        &["Microsoft - Xbox 360"]
    } else if low.contains("dreamcast") {
        &["Sega - Dreamcast"]
    } else {
        &[
            "Sony - PlayStation 2",
            "Nintendo - Nintendo 64",
            "Sony - PlayStation",
            "Nintendo - GameCube",
            "Nintendo - Super Nintendo Entertainment System",
        ]
    }
}

/// Cleans a ROM title aggressively for online API search (strips serial codes, dots, disc tags, etc.).
pub fn clean_search_title(raw: &str) -> String {
    let mut s = raw.replace(['.', '_'], " ");
    // Remove bracketed/parenthesized tags
    let mut stripped = String::with_capacity(s.len());
    let mut dp = 0usize;
    let mut db = 0usize;
    for ch in s.chars() {
        match ch {
            '(' => dp += 1,
            ')' => dp = dp.saturating_sub(1),
            '[' => db += 1,
            ']' => db = db.saturating_sub(1),
            _ if dp == 0 && db == 0 => stripped.push(ch),
            _ => {}
        }
    }
    s = stripped;
    // Strip common disc/serial tokens
    let skip_words = [
        "disc", "disk", "cd1", "cd2", "usa", "eur", "europe", "jpn", "japan", "ntsc", "pal",
        "ps2", "ps1", "n64", "iso", "chd", "xiso", "rvz",
    ];
    let words: Vec<&str> = s
        .split_whitespace()
        .filter(|w| {
            let low = w.to_ascii_lowercase();
            if skip_words.contains(&low.as_str()) {
                return false;
            }
            // Skip serials like SLUS-20228 / SCUS-97129
            if (low.starts_with("slus") || low.starts_with("scus") || low.starts_with("sles"))
                && low.len() >= 8
            {
                return false;
            }
            true
        })
        .collect();
    words.join(" ").trim_matches(|c| c == '-' || c == ':').trim().to_string()
}

fn cache_path(game_id: &str, key: &str) -> PathBuf {
    let lower = key.to_lowercase();
    let clean = lower.split('?').next().unwrap_or("");
    let ext = if clean.ends_with(".png") {
        "png"
    } else if clean.ends_with(".webp") {
        "webp"
    } else {
        "jpg"
    };
    let mut hasher = DefaultHasher::new();
    game_id.hash(&mut hasher);
    key.hash(&mut hasher);
    let h = hasher.finish();
    covers_dir().join(format!("{}_{:012x}.{}", game_id, h, ext))
}

pub fn import_local_cover(game_id: &str, src: &Path) -> Result<String, String> {
    if !src.is_file() {
        return Err("La imagen seleccionada no existe.".into());
    }
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("png");
    let dest = cache_path(game_id, &format!("local.{}", ext));
    fs::copy(src, &dest).map_err(|e| format!("Error al copiar portada: {}", e))?;
    Ok(dest.to_string_lossy().to_string())
}

pub fn download_cover(game_id: &str, url: &str) -> Result<String, String> {
    let resp = ureq::get(url)
        .set("User-Agent", "OptiX/1.0 (Linux Game Launcher)")
        .call()
        .map_err(|e| format!("Error descargando portada: {}", e))?;
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(15 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Error leyendo imagen: {}", e))?;
    if bytes.len() < 512 {
        return Err("Imagen vacía o inválida.".into());
    }
    let dest = cache_path(game_id, url);
    fs::write(&dest, &bytes).map_err(|e| format!("Error guardando portada: {}", e))?;
    Ok(dest.to_string_lossy().to_string())
}

/// Builds candidate Libretro Thumbnail CDN URLs (zero API key, covers retro consoles: PS1, PS2, N64, GC, Xbox, etc.).
fn libretro_thumbnail_urls(game_name: &str, platform: &str, rom_path: &str) -> Vec<(String, String)> {
    let systems = libretro_systems_for_platform(platform);
    let mut name_variants: Vec<String> = Vec::new();

    // 1. Exact ROM stem first (best match for No-Intro / Redump naming like "Super Mario 64 (USA)")
    if !rom_path.trim().is_empty() {
        if let Some(stem) = Path::new(rom_path).file_stem().and_then(|s| s.to_str()) {
            let clean_stem = if stem.to_ascii_lowercase().ends_with(".xiso") {
                &stem[..stem.len() - 5]
            } else {
                stem
            };
            let san = libretro_sanitize(clean_stem);
            if !san.is_empty() {
                name_variants.push(san);
            }
        }
    }

    // 2. Cleaned title + common No-Intro / Redump region tags
    let base = libretro_sanitize(&clean_search_title(game_name));
    if !base.is_empty() {
        for suffix in [
            " (USA)",
            " (USA) (En,Fr,Es)",
            " (USA) (En,Fr,De,Es,It)",
            " (Europe)",
            " (Europe) (En,Fr,De,Es,It)",
            " (World)",
            " (Japan)",
            "",
        ] {
            let cand = format!("{}{}", base, suffix);
            if !name_variants.contains(&cand) {
                name_variants.push(cand);
            }
        }
    }

    let mut urls = Vec::new();
    for sys in systems {
        let enc_sys = url_encode(sys);
        for folder in ["Named_Boxarts", "Named_Titles"] {
            for nv in &name_variants {
                let url = format!(
                    "https://thumbnails.libretro.com/{}/{}/{}.png",
                    enc_sys,
                    folder,
                    url_encode(nv)
                );
                urls.push((format!("{} ({})", nv, sys), url));
            }
        }
    }
    urls
}

fn search_steamgriddb_query(query: &str, key: &str, out: &mut Vec<CoverCandidate>) {
    let q = query.trim();
    if q.is_empty() || key.is_empty() {
        return;
    }
    let auth = format!("Bearer {}", key);
    let search_url = format!(
        "https://www.steamgriddb.com/api/v2/search/autocomplete/{}",
        url_encode(q)
    );
    let Ok(resp) = ureq::get(&search_url)
        .set("Authorization", &auth)
        .set("User-Agent", "OptiX/1.0")
        .call()
    else {
        return;
    };
    let Ok(val) = resp.into_json::<serde_json::Value>() else {
        return;
    };
    let Some(arr) = val.get("data").and_then(|d| d.as_array()) else {
        return;
    };

    for g in arr.iter().take(4) {
        let Some(sgdb_id) = g.get("id").and_then(|x| x.as_u64()) else {
            continue;
        };
        let title = g
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or(q)
            .to_string();

        // Priority for spinning optical discs: square 512x512/1024x1024 grids -> any grids -> icons!
        let endpoints = [
            format!(
                "https://www.steamgriddb.com/api/v2/grids/game/{}?dimensions=512x512,1024x1024&limit=4",
                sgdb_id
            ),
            format!(
                "https://www.steamgriddb.com/api/v2/grids/game/{}?limit=4",
                sgdb_id
            ),
            format!(
                "https://www.steamgriddb.com/api/v2/icons/game/{}?limit=2",
                sgdb_id
            ),
        ];

        let mut added_for_game = 0usize;
        for ep in endpoints {
            if added_for_game >= 4 {
                break;
            }
            if let Ok(gresp) = ureq::get(&ep)
                .set("Authorization", &auth)
                .set("User-Agent", "OptiX/1.0")
                .call()
            {
                if let Ok(gval) = gresp.into_json::<serde_json::Value>() {
                    if let Some(items) = gval.get("data").and_then(|d| d.as_array()) {
                        for item in items.iter().take(4) {
                            if let Some(url) = item.get("url").and_then(|x| x.as_str()) {
                                if out.iter().any(|r| r.url == url) {
                                    continue;
                                }
                                let thumb = item
                                    .get("thumb")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or(url);
                                out.push(CoverCandidate {
                                    provider: "SteamGridDB".into(),
                                    title: title.clone(),
                                    url: url.into(),
                                    thumb: thumb.into(),
                                });
                                added_for_game += 1;
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn search_covers_online(
    query: &str,
    steamgriddb_key: &str,
    platform: &str,
    rom_path: &str,
) -> Vec<CoverCandidate> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let mut results = Vec::new();
    let key = steamgriddb_key.trim();

    // 1. SteamGridDB (exact query, plus cleaned retry if needed)
    if !key.is_empty() {
        search_steamgriddb_query(q, key, &mut results);
        if results.is_empty() {
            let cleaned = clean_search_title(q);
            if !cleaned.is_empty() && cleaned != q {
                search_steamgriddb_query(&cleaned, key, &mut results);
            }
        }
        if results.is_empty() {
            // Retry short title before ':' or '-' (e.g. "Zelda - Ocarina of Time" -> "Ocarina of Time")
            if let Some((_, right)) = q.split_once(" - ") {
                search_steamgriddb_query(right.trim(), key, &mut results);
            } else if let Some((left, _)) = q.split_once(':') {
                search_steamgriddb_query(left.trim(), key, &mut results);
            }
        }
    }

    // 2. Libretro Thumbnails CDN (open catalog per console — checks HEAD quickly for real matches!)
    let lr_urls = libretro_thumbnail_urls(q, platform, rom_path);
    let mut lr_found = 0usize;
    for (title, url) in lr_urls.into_iter().take(12) {
        if lr_found >= 3 {
            break;
        }
        if ureq::head(&url)
            .set("User-Agent", "OptiX/1.0")
            .call()
            .is_ok()
        {
            results.push(CoverCandidate {
                provider: "Libretro".into(),
                title,
                url: url.clone(),
                thumb: url,
            });
            lr_found += 1;
        }
    }

    // 3. Steam Store Public Search API (zero API key required — great for PC & multiplatform titles)
    let enc = url_encode(&clean_search_title(q));
    let steam_url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=spanish&cc=US",
        enc
    );
    if let Ok(resp) = ureq::get(&steam_url).set("User-Agent", "OptiX/1.0").call() {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(items) = val.get("items").and_then(|d| d.as_array()) {
                for item in items.iter().take(6) {
                    let Some(appid) = item.get("id").and_then(|x| x.as_u64()) else {
                        continue;
                    };
                    let title = item
                        .get("name")
                        .and_then(|x| x.as_str())
                        .unwrap_or(q)
                        .to_string();
                    let portrait = format!(
                        "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_600x900_2x.jpg",
                        appid
                    );
                    let header = item
                        .get("tiny_image")
                        .and_then(|x| x.as_str())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| {
                            format!(
                                "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                                appid
                            )
                        });
                    results.push(CoverCandidate {
                        provider: "Steam".into(),
                        title,
                        url: portrait,
                        thumb: header,
                    });
                }
            }
        }
    }

    results.truncate(16);
    results
}

/// Automatically finds and downloads the best cover for a single game:
/// 1. SteamGridDB (exact Steam AppID for Steam games, smart title + square disc art for Emulators/Lutris)
/// 2. Libretro Thumbnails CDN (per-console retro boxart/title catalog — no API key needed!)
/// 3. Steam Store public search / CDN fallback
pub fn auto_fetch_cover_for_game(
    game_id: &str,
    game_name: &str,
    source: &str,
    source_id: &str,
    platform: &str,
    rom_path: &str,
    steamgriddb_key: &str,
) -> Result<String, String> {
    let key = steamgriddb_key.trim();

    // 1. Exact SteamGridDB lookup by Steam AppID if this is a Steam game
    if !key.is_empty() && source == "steam" && !source_id.trim().is_empty() {
        let auth = format!("Bearer {}", key);
        let urls = [
            format!(
                "https://www.steamgriddb.com/api/v2/grids/steam/{}?dimensions=512x512,1024x1024&limit=1",
                source_id.trim()
            ),
            format!(
                "https://www.steamgriddb.com/api/v2/grids/steam/{}?limit=1",
                source_id.trim()
            ),
        ];
        for url in urls {
            if let Ok(resp) = ureq::get(&url)
                .set("Authorization", &auth)
                .set("User-Agent", "OptiX/1.0")
                .call()
            {
                if let Ok(val) = resp.into_json::<serde_json::Value>() {
                    if let Some(img_url) = val
                        .get("data")
                        .and_then(|d| d.as_array())
                        .and_then(|arr| arr.first())
                        .and_then(|item| item.get("url"))
                        .and_then(|u| u.as_str())
                    {
                        if let Ok(path) = download_cover(game_id, img_url) {
                            return Ok(path);
                        }
                    }
                }
            }
        }
    }

    // 2. SteamGridDB smart search (square 512x512/1024x1024 disc art + grids + icons)
    if !key.is_empty() {
        let mut sgdb = Vec::new();
        search_steamgriddb_query(game_name, key, &mut sgdb);
        if sgdb.is_empty() {
            let cleaned = clean_search_title(game_name);
            if !cleaned.is_empty() && cleaned != game_name {
                search_steamgriddb_query(&cleaned, key, &mut sgdb);
            }
        }
        if sgdb.is_empty() {
            if let Some((left, _)) = game_name.split_once(':') {
                search_steamgriddb_query(left.trim(), key, &mut sgdb);
            }
        }
        for cand in sgdb.iter().take(4) {
            if let Ok(path) = download_cover(game_id, &cand.url) {
                return Ok(path);
            }
            if cand.thumb != cand.url {
                if let Ok(path) = download_cover(game_id, &cand.thumb) {
                    return Ok(path);
                }
            }
        }
    }

    // 3. Libretro Thumbnails CDN fallback (ideal for PS1, PS2, N64, GameCube, Wii, Xbox, Dreamcast, PSP, GBA, NDS!)
    if source == "emulator" || !rom_path.trim().is_empty() {
        for (_, url) in libretro_thumbnail_urls(game_name, platform, rom_path)
            .into_iter()
            .take(18)
        {
            if let Ok(path) = download_cover(game_id, &url) {
                return Ok(path);
            }
        }
    }

    // 4. Steam Store fallback (works without API key for PC/Lutris/multiplatform games)
    let enc = url_encode(&clean_search_title(game_name));
    let steam_url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=spanish&cc=US",
        enc
    );
    if let Ok(resp) = ureq::get(&steam_url).set("User-Agent", "OptiX/1.0").call() {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(items) = val.get("items").and_then(|d| d.as_array()) {
                for item in items.iter().take(2) {
                    if let Some(appid) = item.get("id").and_then(|x| x.as_u64()) {
                        let u1 = format!(
                            "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_600x900_2x.jpg",
                            appid
                        );
                        if let Ok(path) = download_cover(game_id, &u1) {
                            return Ok(path);
                        }
                        let u2 = format!(
                            "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                            appid
                        );
                        if let Ok(path) = download_cover(game_id, &u2) {
                            return Ok(path);
                        }
                    }
                }
            }
        }
    }

    // 5. Direct Steam CDN last resort for Steam games
    if source == "steam" && !source_id.trim().is_empty() {
        for suffix in ["library_600x900_2x.jpg", "header.jpg"] {
            let u = format!(
                "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/{}",
                source_id.trim(),
                suffix
            );
            if let Ok(path) = download_cover(game_id, &u) {
                return Ok(path);
            }
        }
    }

    Err(format!("Sin portada encontrada para '{}'", game_name))
}

/// Validates a SteamGridDB API key against the live endpoint.
pub fn verify_steamgriddb_key(key: &str) -> Result<(), String> {
    let k = key.trim();
    if k.is_empty() {
        return Err("API key vacía".into());
    }
    let resp = ureq::get("https://www.steamgriddb.com/api/v2/search/autocomplete/halo")
        .set("Authorization", &format!("Bearer {}", k))
        .set("User-Agent", "OptiX/1.0")
        .call();
    match resp {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(401, _)) | Err(ureq::Error::Status(403, _)) => {
            Err("API KEY DE STEAMGRIDDB INVÁLIDA (401)".into())
        }
        Err(e) => Err(format!("Error conectando a SteamGridDB: {}", e)),
    }
}
