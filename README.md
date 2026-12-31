# OptiX

Lanzador unificado de juegos para Linux escrito en **Rust** (`eframe`/`egui` + OpenGL + SQLite), inspirado en el **Dashboard de la Xbox Original (2001)** y la estética retro **Y2K** en tonos morados con **Rize Kamishiro**.

Reúne en un solo lugar tus juegos de **Steam**, **Lutris**, **emuladores** y juegos manuales dentro de un **arco curvo de discos ópticos giratorios**.

![Inicio de OptiX](docs/screenshots/home.jpg)

---

## Capturas

| Biblioteca (Arco de discos) | Emuladores |
| :---: | :---: |
| ![Biblioteca](docs/screenshots/library.jpg) | ![Emuladores](docs/screenshots/emulators.jpg) |

![Ajustes](docs/screenshots/settings.jpg)

---

## Qué incluye

- **Fuentes unificadas**: sincronización automática con **Steam** (nativo/Flatpak), **Lutris** (`pga.db`), **Heroic** (opcional), **emuladores** y juegos añadidos manualmente.
- **Emuladores listos para lanzar ROMs directo a pantalla completa**: PCSX2, DuckStation, RPCS3, PPSSPP, Rosalie's Mupen GUI (RMG), Dolphin, Cemu, melonDS, mGBA, Switch, 3DS, xemu, Xenia, Flycast y RetroArch (con detección automática de Flatpak y `--file-forwarding`).
- **Portadas automáticas en los discos**: descarga carátulas desde **SteamGridDB** (API Key opcional), **Libretro Thumbnails** (sin API Key, ideal para consolas retro) y **Steam Store**, además de portadas locales.
- **Experiencia de consola**: audio procedural estilo Xbox Original con **auto-muteo** al abrir un juego o minimizar, bloqueo anti doble inicio, soporte de **mando/gamepad** y pantalla completa sin bordes (`F11` / `Alt + Enter`).

---

## Controles básicos

- **Navegar**: `↑` `↓` / `W` `S` / rueda del ratón / D-Pad
- **Filtros**: `←` `→` / `Q` `E` / `LB` `RB`
- **Jugar / Seleccionar**: `Enter` / clic / `A`
- **Volver**: `Esc` / `B`
- **Detalles y portadas**: `I` / `X` / clic derecho
- **Favorito**: `F` / `Y`
- **Pantalla completa sin bordes**: `F11` o `Alt + Enter`

---

## Instalación (Linux / Arch / CachyOS)

Requisitos: `rust`, `sqlite`, `alsa-lib`, `libudev`, `kdialog` (o `zenity`) y `python-pillow` (para el instalador de íconos).

```bash
git clone https://github.com/Aguilar06/Gdisks.git
cd Gdisks
chmod +x install_desktop.sh
./install_desktop.sh
```

Para compilar o probar sin instalar:

```bash
cargo test
cargo run --release
```
