# MoonBlox (Rust) v1.1.0

Launcher **legit e independiente**: no usa Bloxstrap ni Lucy's Bloxstrap, ni
siquiera si tienen registrado el protocolo `roblox://` en tu PC. Lanza
**directamente** el `RobloxPlayerBeta.exe` oficial de
`%LOCALAPPDATA%\Roblox\Versions` (nunca la copia de otro launcher) y le pasa
el arranque como argumento, sin pasar por el protocolo de Windows.
No es Roblox reescrito: usa el cliente oficial. Sin inyección, sin exploits,
sin pedir contraseña.

- Doble clic: abre la ventana de MoonBlox (launcher). Roblox NO se abre solo: ajustas FPS/calidad/mod visual y pulsas «Jugar».
- Animaciones suaves estilo Apple en ventana, instaladores y web (entrada escalonada, hover con escala, reveal al scroll).
- `moonblox play <placeId>` · `fps <30-1000>` · `quality <1-10>` · `cache` · `info` · `dry-run`
- **Mods visuales** (FastFlags): `moonblox visual rendimiento|equilibrado|ultra|sin-sombras`
  (MSAA + sombras + calidad; se aplica al abrir Roblox).
- **Anti-hacks**: `moonblox hacks` detecta executors conocidos (KRNL, Fluxus,
  JJSploit, Synapse X…) en Escritorio/Descargas/AppData por nombre exacto;
  `moonblox hacks borrar` los borra. Nombres ambiguos legit (Delta, Electron)
  no se tocan.
- Requiere el Roblox oficial instalado (roblox.com).
- Compilar: `cargo build --release` (Windows: `--target x86_64-pc-windows-gnu`).
- Tests: `cargo test` (8/8).

## Descargar
Instalador de doble clic (eliges dónde instalarlo; se borra del todo desde ahí):
https://github.com/SoyHckrcitoo/moonblox/releases/latest
Web: https://soyhckrcitoo.github.io/moonblox/
Discord: https://discord.gg/N5BPNCdPkS · MoontopiaSMP.aternos.me:43691
