//! MoonBlox — launcher legit e INDEPENDIENTE (no usa Bloxstrap ni Lucy's Bloxstrap).
//! NO es un cliente de Roblox reescrito: lanza directamente el Roblox oficial
//! instalado (RobloxPlayerBeta.exe), aplica FastFlags (ClientAppSettings.json)
//! y atajos útiles. Nunca abre el protocolo roblox:// de Windows: si otro
//! launcher (Bloxstrap/Lucy's) lo tiene registrado, no se le llama jamás.
//! Sin inyección, sin exploits, sin tocar cuentas ni contraseñas.
#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod ui;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
struct Config {
    fps: u32,
    graphics_quality: u32,
    disable_telemetry: bool,
    visual: String, // mod visual: rendimiento | equilibrado | ultra | sin-sombras
}
impl Default for Config {
    fn default() -> Self { Self { fps: 240, graphics_quality: 10, disable_telemetry: true, visual: "equilibrado".into() } }
}
/// (MSAA, intensidad de sombras) de cada mod visual. Solo FastFlags oficiales:
/// nada de inyectar texturas ni tocar archivos del cliente.
fn visual_preset(name: &str) -> Option<(u32, u32)> {
    match name {
        "rendimiento" => Some((1, 25)),
        "equilibrado" => Some((2, 75)),
        "ultra" => Some((4, 100)),
        "sin-sombras" => Some((1, 0)),
        _ => None,
    }
}
impl Config {
    fn to_fastflags_json(&self) -> String {
        format!(
            "{{\n  \"DFIntTaskSchedulerTargetFps\": {},\n  \"FIntDebugForceMSAASamples\": {},\n  \"FFlagDebugGraphicsPreferD3D11\": true,\n  \"FIntRenderShadowIntensity\": {},\n  \"DFIntDebugFRMQualityLevelOverride\": {},\n  \"DFIntConnectionMTUSize\": 900{}\n}}\n",
            self.fps,
            visual_preset(&self.visual).unwrap_or((2, 75)).0,
            visual_preset(&self.visual).unwrap_or((2, 75)).1,
            self.graphics_quality,
            if self.disable_telemetry { ",\n  \"FFlagDebugDisableTelemetryEphemeralCounter\": true,\n  \"FFlagDebugDisableTelemetryEphemeralStat\": true" } else { "" }
        )
    }
    fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.lines() {
            let line = line.trim();
            if let Some((k, v)) = line.split_once('=') {
                match (k.trim(), v.trim()) {
                    ("fps", v) => c.fps = v.parse().unwrap_or(c.fps).clamp(30, 1000),
                    ("graphics_quality", v) => c.graphics_quality = v.parse().unwrap_or(c.graphics_quality).clamp(1, 10),
                    ("disable_telemetry", v) => c.disable_telemetry = v == "true",
                    ("visual", v) if visual_preset(v).is_some() => c.visual = v.to_string(),
                    _ => {}
                }
            }
        }
        c
    }
    fn serialize(&self) -> String {
        format!("fps={}\ngraphics_quality={}\ndisable_telemetry={}\nvisual={}\n", self.fps, self.graphics_quality, self.disable_telemetry, self.visual)
    }
}

fn config_path() -> PathBuf {
    let base = env::var("APPDATA").or_else(|_| env::var("HOME")).unwrap_or_else(|_| ".".into());
    Path::new(&base).join("MoonBlox").join("config.txt")
}
fn load_config() -> Config {
    fs::read_to_string(config_path()).map(|t| Config::parse(&t)).unwrap_or_default()
}
fn save_config(c: &Config) -> std::io::Result<()> {
    let p = config_path();
    if let Some(dir) = p.parent() { fs::create_dir_all(dir)?; }
    fs::write(p, c.serialize())
}

/// ¿Es una ruta de otro launcher (Bloxstrap / Lucy's Bloxstrap y forks)?
/// Esos guardan su propia copia de Roblox; MoonBlox no la usa nunca.
fn is_other_launcher_path(p: &Path) -> bool {
    p.to_string_lossy().to_lowercase().contains("bloxstrap")
}

/// Encuentra la versión más reciente del Roblox Player OFICIAL (Windows).
/// Solo busca en las carpetas oficiales de Roblox, nunca en Bloxstrap/Lucy's.
fn find_roblox_player() -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(local) = env::var("LOCALAPPDATA") {
        roots.push(Path::new(&local).join("Roblox").join("Versions"));
    }
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = env::var(var) {
            roots.push(Path::new(&pf).join("Roblox").join("Versions"));
        }
    }
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for versions in roots {
        if is_other_launcher_path(&versions) { continue; }
        let Ok(entries) = fs::read_dir(&versions) else { continue };
        for entry in entries.flatten() {
            let exe = entry.path().join("RobloxPlayerBeta.exe");
            if exe.exists() && !is_other_launcher_path(&exe) {
                let mtime = entry.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) { best = Some((mtime, exe)); }
            }
        }
    }
    best.map(|(_, p)| p)
}
fn apply_fastflags(cfg: &Config) -> std::io::Result<PathBuf> {
    let exe = find_roblox_player().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "Roblox no encontrado"))?;
    let dir = exe.parent().unwrap().join("ClientSettings");
    fs::create_dir_all(&dir)?;
    let file = dir.join("ClientAppSettings.json");
    fs::write(&file, cfg.to_fastflags_json())?;
    Ok(file)
}
/// Argumento de arranque que se pasa DIRECTAMENTE al exe oficial.
/// Es el mismo string que Windows pasaría al handler del protocolo, pero
/// entregado a mano a RobloxPlayerBeta.exe: así da igual quién tenga
/// registrado roblox:// en el PC (Bloxstrap, Lucy's…), no se le llama.
fn launch_arg(place_id: Option<&str>) -> String {
    match place_id {
        Some(id) if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) =>
            format!("roblox://experiences/start?placeId={}", id),
        _ => "roblox-player:1+launchmode:App".to_string(),
    }
}

fn launch(place_id: Option<&str>) -> std::io::Result<PathBuf> {
    let exe = find_roblox_player().ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "No se encontró el Roblox oficial instalado. Instálalo desde roblox.com \
         (MoonBlox no usa la copia de Bloxstrap/Lucy's Bloxstrap).",
    ))?;
    let mut cmd = Command::new(&exe);
    cmd.arg(launch_arg(place_id));
    if let Some(dir) = exe.parent() { cmd.current_dir(dir); }
    cmd.spawn()?;
    Ok(exe)
}
/// Nombres EXACTOS de hacks/executors conocidos de Roblox (archivo o carpeta).
/// Solo coincidencias exactas de nombre: nada de borrar por parecido, para no
/// cargarse programas legit con nombres similares (Delta, Electron, Codex...).
const KNOWN_HACKS: &[&str] = &[
    "krnl.exe", "krnl", "fluxus.exe", "fluxus", "jjsploit.exe", "jjsploit",
    "synapse x.exe", "synapsex.exe", "script-ware.exe", "scriptware.exe",
    "arceus x.exe", "arceusx.exe", "hydrogen.exe", "trigon.exe", "evon.exe",
    "nihon.exe", "valyse.exe", "sentinel.exe", "coco z.exe", "cocoz.exe",
    "wearedevs.exe", "wearedevs", "rbxhack.exe", "robloxhack.exe",
    "roblox hack.exe", "aimbot roblox.exe", "esp roblox.exe",
];
fn is_known_hack_name(name: &str) -> bool {
    KNOWN_HACKS.contains(&name.trim().to_lowercase().as_str())
}
/// Sitios donde suelen acabar descargados: Escritorio, Descargas y AppData
/// (solo primer nivel, sin escarbar documentos personales).
fn hack_scan_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(home) = env::var("USERPROFILE").or_else(|_| env::var("HOME")) {
        for sub in ["Desktop", "Downloads", "Escritorio", "Descargas"] {
            dirs.push(Path::new(&home).join(sub));
        }
    }
    for var in ["LOCALAPPDATA", "APPDATA"] {
        if let Ok(d) = env::var(var) { dirs.push(PathBuf::from(d)); }
    }
    dirs
}
fn find_hacks() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for dir in hack_scan_dirs() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                if is_known_hack_name(&e.file_name().to_string_lossy()) {
                    found.push(e.path());
                }
            }
        }
    }
    found.sort(); found.dedup(); found
}
/// Borra SOLO lo detectado por find_hacks (nombres exactos conocidos).
fn delete_hacks(found: &[PathBuf]) -> (usize, usize) {
    let (mut ok, mut fail) = (0, 0);
    for p in found {
        let r = if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) };
        if r.is_ok() { ok += 1 } else { fail += 1 }
    }
    (ok, fail)
}
fn clear_cache() -> std::io::Result<u64> {
    let local = env::var("LOCALAPPDATA").unwrap_or_default();
    let cache = Path::new(&local).join("Temp").join("Roblox");
    let mut freed = 0u64;
    if cache.exists() {
        for e in fs::read_dir(&cache)?.flatten() {
            if let Ok(m) = e.metadata() { freed += m.len(); }
            let _ = if e.path().is_dir() { fs::remove_dir_all(e.path()) } else { fs::remove_file(e.path()) };
        }
    }
    Ok(freed)
}
fn print_help() {
    println!("MoonBlox 1.2.0 — launcher legit e independiente para Roblox (cliente oficial, sin Bloxstrap/Lucy's)\n");
    println!("Uso: moonblox [comando]");
    println!("  (sin comando)        Abre la ventana de MoonBlox (launcher)");
    println!("  play <placeId>       Abre un juego por su ID");
    println!("  fps <30-1000>        FPS objetivo (desbloqueo de FPS)");
    println!("  quality <1-10>       Calidad gráfica");
    println!("  visual <preset>      Mod visual: rendimiento|equilibrado|ultra|sin-sombras");
    println!("  hacks                Detecta hacks/executors conocidos (no borra)");
    println!("  hacks borrar         Detecta y BORRA los hacks conocidos");
    println!("  cache                Limpia la caché temporal de Roblox");
    println!("  info                 Muestra config y ruta de Roblox detectada");
    println!("  dry-run              Muestra qué haría, sin tocar nada");
}
fn cli_main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut cfg = load_config();
    match args.first().map(|s| s.as_str()) {
        None => {
            match apply_fastflags(&cfg) {
                Ok(f) => println!("FastFlags aplicados: {}", f.display()),
                Err(e) => println!("Aviso: no se aplicaron FastFlags ({e}). ¿Roblox instalado?"),
            }
            match launch(None) { Ok(exe) => println!("Abriendo Roblox oficial directamente: {}", exe.display()), Err(e) => eprintln!("Error: {e}") }
        }
        Some("play") => {
            let _ = apply_fastflags(&cfg);
            match launch(args.get(1).map(|s| s.as_str())) {
                Ok(exe) => println!("Abriendo Roblox oficial directamente: {}", exe.display()),
                Err(e) => eprintln!("Error: {e}"),
            }
        }
        Some("fps") => {
            if let Some(v) = args.get(1).and_then(|s| s.parse::<u32>().ok()) {
                cfg.fps = v.clamp(30, 1000);
                let _ = save_config(&cfg);
                println!("FPS objetivo: {}", cfg.fps);
            } else { eprintln!("Uso: moonblox fps <30-1000>"); }
        }
        Some("quality") => {
            if let Some(v) = args.get(1).and_then(|s| s.parse::<u32>().ok()) {
                cfg.graphics_quality = v.clamp(1, 10);
                let _ = save_config(&cfg);
                println!("Calidad gráfica: {}", cfg.graphics_quality);
            } else { eprintln!("Uso: moonblox quality <1-10>"); }
        }
        Some("visual") => {
            match args.get(1).map(|s| s.to_lowercase()) {
                Some(v) if visual_preset(&v).is_some() => {
                    cfg.visual = v;
                    let _ = save_config(&cfg);
                    match apply_fastflags(&cfg) {
                        Ok(_) => println!("Mod visual «{}» aplicado. Abre Roblox con MoonBlox para verlo.", cfg.visual),
                        Err(_) => println!("Mod visual «{}» guardado; se aplicará al abrir Roblox.", cfg.visual),
                    }
                }
                _ => {
                    println!("Mod visual actual: {}", cfg.visual);
                    println!("Uso: moonblox visual rendimiento|equilibrado|ultra|sin-sombras");
                }
            }
        }
        Some("hacks") => {
            let found = find_hacks();
            if found.is_empty() {
                println!("✅ Sin hacks conocidos detectados (Escritorio, Descargas y AppData).");
            } else {
                println!("⚠️ Hacks conocidos detectados ({}):", found.len());
                for p in &found { println!("  - {}", p.display()); }
                if args.get(1).map(|s| s.as_str()) == Some("borrar") {
                    let (ok, fail) = delete_hacks(&found);
                    println!("🗑️ Borrados: {ok}{}", if fail > 0 { format!(" · no se pudieron borrar: {fail} (¿abiertos? ciérralos y repite)") } else { String::new() });
                } else {
                    println!("Para borrarlos: moonblox hacks borrar");
                }
            }
        }
        Some("cache") => match clear_cache() {
            Ok(n) => println!("Caché limpia: {:.1} MB liberados", n as f64 / 1_048_576.0),
            Err(e) => eprintln!("Error: {e}"),
        },
        Some("info") => {
            println!("Config: {}", config_path().display());
            println!("  fps={} quality={} telemetry_off={} visual={}", cfg.fps, cfg.graphics_quality, cfg.disable_telemetry, cfg.visual);
            println!("Roblox: {}", find_roblox_player().map(|p| p.display().to_string()).unwrap_or_else(|| "no detectado".into()));
        }
        Some("dry-run") => {
            println!("[dry-run] FastFlags que se escribirían:\n{}", cfg.to_fastflags_json());
            println!("[dry-run] Roblox detectado: {:?}", find_roblox_player());
            println!("[dry-run] Se lanzaría RobloxPlayerBeta.exe directamente con: {}", launch_arg(None));
            println!("[dry-run] Sin protocolo roblox:// de Windows: Bloxstrap/Lucy's no se abre.");
        }
        Some("help") | Some("--help") | Some("-h") => print_help(),
        Some(other) => { eprintln!("Comando desconocido: {other}\n"); print_help(); std::process::exit(2); }
    }
}


// ---------- Ventana launcher (Windows) ----------
// Al abrir MoonBlox NO se abre Roblox: se abre esta ventana. Roblox solo
// arranca cuando pulsas «Jugar». Sin consola detrás.
#[cfg(windows)]
fn gui_main() {
    use ui::*;
    fn cfg_of(app: &App) -> Config { Config::parse(&app.data) }
    fn refresh(app: &mut App) {
        let c = cfg_of(app);
        app.features = vec![
            format!("FPS objetivo: {}", c.fps),
            format!("Calidad gráfica: {}/10", c.graphics_quality),
            format!("Mod visual: {}", c.visual),
            "Roblox oficial, sin Bloxstrap".into(),
        ];
        for b in app.buttons.iter_mut() {
            match b.id {
                2 => b.label = format!("FPS: {}  (toca para cambiar)", c.fps),
                3 => b.label = format!("Calidad: {}/10  (toca para cambiar)", c.graphics_quality),
                _ => {}
            }
        }
        app.info_line = match find_roblox_player() {
            Some(p) => format!("Roblox detectado: {}", p.display()),
            None => "Roblox oficial no detectado: instálalo desde roblox.com".into(),
        };
    }
    fn save(app: &mut App, c: &Config) {
        app.data = c.serialize();
        let _ = save_config(c);
        refresh(app);
    }
    fn on_click(app: &mut App, id: usize, hwnd: Hwnd) {
        let mut c = cfg_of(app);
        match id {
            1 => {
                app.step("Aplicando tus ajustes…", 40);
                let _ = apply_fastflags(&c);
                match launch(None) {
                    Ok(_) => app.done("Roblox abierto con tus ajustes. Puedes cerrar MoonBlox y a jugar."),
                    Err(e) => app.fail(&format!("No se pudo abrir Roblox: {e}")),
                }
            }
            2 => {
                c.fps = match c.fps { 60 => 120, 120 => 240, 240 => 360, 360 => 1000, _ => 60 };
                save(app, &c);
                app.status = format!("FPS objetivo: {}. Se aplica al pulsar Jugar.", c.fps);
            }
            3 => {
                c.graphics_quality = match c.graphics_quality { 10 => 7, 7 => 5, 5 => 3, 3 => 1, _ => 10 };
                save(app, &c);
                app.status = format!("Calidad gráfica: {}/10. Se aplica al pulsar Jugar.", c.graphics_quality);
            }
            4 => {
                let found = find_hacks();
                if found.is_empty() {
                    app.status = "Sin hacks conocidos detectados. Todo limpio.".into();
                    app.progress = -1;
                } else {
                    let list = found.iter().take(8).map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
                    if confirm(hwnd, &format!("He detectado {} hack(s) conocido(s):\n\n{}\n\n¿Los borro?", found.len(), list), "MoonBlox — anti-hacks") {
                        let (ok, fail) = delete_hacks(&found);
                        app.status = if fail == 0 { format!("Borrados {ok} hack(s).") } else { format!("Borrados {ok}; {fail} no se pudieron (¿abiertos?).") };
                    } else {
                        app.status = "No he borrado nada.".into();
                    }
                    app.progress = -1;
                }
            }
            5 => match clear_cache() {
                Ok(n) => { app.status = format!("Caché limpia: {:.1} MB liberados.", n as f64 / 1_048_576.0); app.progress = -1; }
                Err(e) => app.fail(&format!("No se pudo limpiar la caché: {e}")),
            },
            6 => open_url("https://discord.gg/N5BPNCdPkS"),
            1000..=1003 => {
                if let Some(v) = app.option_data.get(app.selected).cloned() {
                    c.visual = v;
                    save(app, &c);
                    app.status = format!("Mod visual «{}». Se aplica al pulsar Jugar.", c.visual);
                }
            }
            _ => {}
        }
    }
    let c = load_config();
    let presets = ["rendimiento", "equilibrado", "ultra", "sin-sombras"];
    let mut app = App::new(
        "MoonBlox",
        "Soy SoyHckrcitoo. Ajusta lo que quieras y pulsa Jugar:\nRoblox no se abre hasta que tú lo digas.",
        vec![],
        Theme { bg_top: (0,0,0), bg_bottom: (0,0,0), accent_a: (74,222,128), accent_b: (74,222,128), card: (0,0,0), variant: 1 },
        "SoyHckrcitoo · launcher legit, sin Bloxstrap · Discord y MoontopiaSMP en mi web",
        on_click,
    );
    app.data = c.serialize();
    app.selector_label = "Mod visual".into();
    app.options = vec![
        "Rendimiento — más FPS, menos sombras".into(),
        "Equilibrado — lo normal, recomendado".into(),
        "Ultra — mejor imagen".into(),
        "Sin sombras — para PC flojos".into(),
    ];
    app.option_data = presets.iter().map(|s| s.to_string()).collect();
    app.selected = presets.iter().position(|p| *p == c.visual).unwrap_or(1);
    app.add_button(1, "Jugar a Roblox", BtnKind::Primary, 48, 0, 684, 56);
    app.add_button(2, "FPS", BtnKind::Secondary, 48, 0, 684, 48);
    app.add_button(3, "Calidad", BtnKind::Secondary, 48, 0, 684, 40);
    app.add_button(4, "Detectar hacks y borrarlos", BtnKind::Danger, 48, 0, 684, 40);
    app.add_button(5, "Limpiar caché de Roblox", BtnKind::Secondary, 48, 0, 684, 40);
    app.add_button(6, "Mi Discord", BtnKind::Ghost, 48, 0, 684, 34);
    app.status = "Elige ajustes y pulsa «Jugar a Roblox».".into();
    refresh(&mut app);
    run(app, "MoonBlox", 780, 960);
}

fn main() {
    // Sin argumentos en Windows = ventana launcher (no abre Roblox solo).
    // Con argumentos = comandos de siempre (play, fps, visual, hacks...).
    #[cfg(windows)]
    if env::args().len() <= 1 { gui_main(); return; }
    cli_main();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config_roundtrip() {
        let c = Config { fps: 360, graphics_quality: 7, disable_telemetry: false, visual: "ultra".into() };
        assert_eq!(Config::parse(&c.serialize()), c);
    }
    #[test] fn fps_clamped() {
        assert_eq!(Config::parse("fps=99999").fps, 1000);
        assert_eq!(Config::parse("fps=1").fps, 30);
    }
    #[test] fn fastflags_contains_fps() {
        let j = Config::default().to_fastflags_json();
        assert!(j.contains("\"DFIntTaskSchedulerTargetFps\": 240"));
        assert!(j.starts_with('{') && j.trim_end().ends_with('}'));
    }
    #[test] fn launch_arg_app_and_play() {
        assert_eq!(launch_arg(None), "roblox-player:1+launchmode:App");
        assert_eq!(launch_arg(Some("1818")), "roblox://experiences/start?placeId=1818");
        assert_eq!(launch_arg(Some("abc")), "roblox-player:1+launchmode:App");
        assert_eq!(launch_arg(Some("")), "roblox-player:1+launchmode:App");
    }
    #[test] fn other_launcher_paths_rejected() {
        assert!(is_other_launcher_path(Path::new(r"C:\Users\x\AppData\Local\Bloxstrap\Versions\version-1\RobloxPlayerBeta.exe")));
        assert!(is_other_launcher_path(Path::new(r"C:\Users\x\AppData\Local\LucysBloxstrap\Versions\version-1\RobloxPlayerBeta.exe")));
        assert!(!is_other_launcher_path(Path::new(r"C:\Users\x\AppData\Local\Roblox\Versions\version-1\RobloxPlayerBeta.exe")));
    }
    #[test] fn visual_presets() {
        assert_eq!(visual_preset("ultra"), Some((4, 100)));
        assert_eq!(visual_preset("sin-sombras"), Some((1, 0)));
        assert_eq!(visual_preset("inventado"), None);
        let mut c = Config::default(); c.visual = "ultra".into();
        assert!(c.to_fastflags_json().contains("\"FIntDebugForceMSAASamples\": 4"));
        assert_eq!(Config::parse("visual=ultra").visual, "ultra");
        assert_eq!(Config::parse("visual=basura").visual, "equilibrado");
    }
    #[test] fn hack_names_exact_only() {
        assert!(is_known_hack_name("KRNL.exe"));
        assert!(is_known_hack_name("jjsploit"));
        assert!(!is_known_hack_name("delta.exe")); // nombre legit ambiguo: no tocar
        assert!(!is_known_hack_name("electron.exe"));
        assert!(!is_known_hack_name("krnl-tarea-del-instituto.docx"));
        assert!(!is_known_hack_name("RobloxPlayerBeta.exe"));
    }
    #[test] fn bad_config_uses_defaults() {
        assert_eq!(Config::parse("basura\nfps=abc"), Config::default());
    }
}
