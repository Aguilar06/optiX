# OptiX

**OptiX** es un lanzador unificado de juegos para Linux escrito en **Rust nativo** (`eframe`/`egui` + OpenGL + SQLite + `rodio` + `gilrs`), inspirado en el **Dashboard de la Xbox Original (2001)** y la estética retro **Y2K Cyber-Archive** en tonos morados con **Rize Kamishiro** (*Tokyo Ghoul*).

Reúne tus juegos de **Steam**, **Lutris**, **emuladores** (PS1, PS2, PS3, PSP, N64, GameCube/Wii, Wii U, NDS, 3DS, Switch, GBA, Xbox, Dreamcast, RetroArch) y juegos añadidos manualmente dentro de un **arco curvo de discos ópticos giratorios**.

---

## Características principales

### Estética Xbox Original Morada × Y2K
- **Inicio estilo Xbox 2001** con 4 nodos curvos de cristal, pestañas biseladas, fondo retro Y2K (*Rize Kamishiro*, orquídeas digitales, scanlines CRT, coordenadas dinámicas y mini ecualizador LCD) y pie curvo con `(B) VOLVER` / `(A) SELECCIONAR`.
- **Biblioteca en arco curvo (`OPTIX HARD DISK`)**: cada juego se muestra como un **disco óptico CD/DVD iridiscente con su portada impresa** que gira sobre un riel orbital curvo y acelera al iniciarlo.
- **Pantallas fieles al dashboard clásico**: `BIBLIOTECA` (Hard Disk), `DETALLES DEL DISCO`, `EMULADORES` (estilo Audio CD), `FUENTES` (estilo Network Settings) y `AJUSTES` (con orbe de íconos dinámicos).
- **Pantalla completa sin bordes**: alternable al instante con **`F11`** o **`Alt + Enter`** (y configurable en `AJUSTES → VIDEO Y CRT`).

### Fuentes unificadas y emuladores
- **Steam** (nativo y Flatpak): lee `libraryfolders.vdf`, `appmanifest_*.acf` y portadas locales de `librarycache`.
- **Lutris** (nativo y Flatpak): lee directamente `pga.db` y su caché de portadas.
- **Heroic Games Launcher** (Epic / GOG) y **juegos manuales** desde cualquier carpeta (AppImage, ejecutables nativos, scripts `.sh`, Wine/Proton, ROMs sueltas o URIs).
- **Emuladores preconfigurados con detección en vivo (nativos y Flatpak)**:
  - **PlayStation**: DuckStation (PS1), PCSX2 (PS2), RPCS3 (PS3), PPSSPP (PSP).
  - **Nintendo**: Rosalie's Mupen GUI / RMG (N64), Dolphin (GC/Wii), Cemu (Wii U), melonDS (NDS), mGBA (GBA), Ryujinx/Eden/Yuzu (Switch), Azahar/Citra (3DS).
  - **Xbox / Sega**: xemu (Original Xbox), Xenia (Xbox 360), Flycast (Dreamcast).
  - **Multi-Sistema**: RetroArch + creación de perfiles personalizados.
- **Lanzamiento directo de ROMs**: arranca cada juego de emulador directamente a pantalla completa sin abrir el menú del emulador, usando `--file-forwarding @@ ... @@` en Flatpak y leyendo automáticamente las rutas de ROMs ya configuradas en PCSX2, RMG, Dolphin y DuckStation.

### Portadas automáticas para PC y consolas retro
Descarga portadas automáticamente en segundo plano e imprime cada carátula sobre su disco giratorio:
1. **SteamGridDB** (con API Key opcional en `AJUSTES → PORTADAS ONLINE`, priorizando portadas cuadradas `512×512`/`1024×1024` ideales para discos).
2. **Libretro Thumbnails CDN** (`thumbnails.libretro.com`): respaldo automático sin API Key por consola (`Sony - PlayStation 2`, `Nintendo - Nintendo 64`, `Sony - PlayStation`, `Nintendo - GameCube`, `Microsoft - Xbox`, etc.) para ROMs de consolas clásicas que no existen en Steam.
3. **Steam Store** (sin API Key) y **portadas locales** mediante selector nativo (`kdialog`/`zenity`).

### Audio, mando y protección de sesión
- **Audio procedural estilo Xbox Original** (`rodio`): ambiente espacial y efectos de hover/selección/giro de disco, con **auto-muteo automático** al iniciar un juego, minimizar o perder el foco de ventana.
- **Bloqueo anti doble inicio**: impide lanzar el mismo juego dos veces seguidas y registra sesiones y tiempo jugado en SQLite (`~/.local/share/optix/library.db`).
- **Soporte nativo de mando/gamepad** (`gilrs`) y navegación completa por teclado.

---

## Controles

| Acción | Teclado / Ratón | Mando |
| :--- | :--- | :--- |
| Navegar / Girar arco de discos | `↑` `↓` / `W` `S` / Rueda del ratón | D-Pad / Stick izquierdo |
| Cambiar filtro / categoría | `←` `→` / `Q` `E` | `LB` / `RB` |
| Seleccionar / Lanzar juego | `Enter` / Clic en disco activo | `A` / `✕` |
| Volver / Cerrar diálogo | `Esc` / `Backspace` | `B` / `○` |
| Detalles y portadas del disco | `I` / `X` / Clic derecho | `X` / `□` |
| Marcar favorito | `F` | `Y` / `△` |
| Pantalla completa sin bordes | `F11` o `Alt + Enter` | — |

---

## Requisitos e instalación en Linux (CachyOS / Arch)

### Dependencias
- Rust (`rust` o `rustup`)
- Librerías del sistema: `sqlite`, `alsa-lib`, `systemd-libs` (`libudev`), `wayland`, `mesa`
- Diálogos nativos: `kdialog` (KDE) o `zenity`
- Python 3 + `pillow` (solo para generar los tamaños del ícono al ejecutar `install_desktop.sh`)

### Compilar e instalar en el menú de aplicaciones
```bash
git clone https://github.com/Aguilar06/Gdisks.git
cd Gdisks
chmod +x install_desktop.sh
./install_desktop.sh
```

Esto compila el binario optimizado en Rust, lo instala en `~/.local/bin/optix` y registra el ícono y el acceso directo **OptiX** en `~/.local/share/applications/optix.desktop`.

### Ejecutar en desarrollo / pruebas
```bash
cargo test
cargo run --release
```

---

## Estructura del proyecto

```text
├── Cargo.toml                 # Dependencias y perfil release optimizado
├── install_desktop.sh         # Compila e instala binario, íconos y .desktop
├── assets/                    # Arte Y2K de Rize, base óptica de disco e ícono OptiX
└── src/
    ├── main.rs                # Punto de entrada nativo eframe/OpenGL + tests
    ├── config.rs              # Rutas XDG, migración y perfiles de emuladores
    ├── db.rs                  # Persistencia SQLite (juegos, emuladores, ajustes)
    ├── launcher.rs            # Lanzador seguro, Flatpak file-forwarding y bloqueo anti-duplicado
    ├── covers.rs              # SteamGridDB + Libretro Thumbnails + Steam Store + local
    ├── dialogs.rs             # Selectores nativos no bloqueantes (kdialog / zenity)
    ├── audio.rs               # Sintetizador procedural Xbox + auto-muteo
    ├── gamepad.rs             # Soporte nativo de mando vía gilrs
    ├── importers/             # Importadores: Steam, Lutris, Heroic y Emuladores/ROMs
    └── ui/                    # Interfaz Xbox morada, fondo Y2K, arco curvo y discos giratorios
```
