//! Instalador MoonBlox: instala y borra el launcher legit de Roblox.
//! Un solo .exe, sin consola, sin administrador, negro OLED.
#![windows_subsystem = "windows"]
use moon_installers::*;
use std::fs;
use std::path::PathBuf;

const MOONBLOX_EXE: &[u8] = include_bytes!("../../assets/moonblox.exe");
const VERSION: &str = "1.1.0";

fn default_dir() -> PathBuf { local_appdata().join("MoonBlox") }

// --- Registro (HKCU, sin administrador) ---
#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(key: *mut core::ffi::c_void, sub: *const u16, reserved: u32, class: *const u16, options: u32, sam: u32, sa: *mut core::ffi::c_void, out: *mut *mut core::ffi::c_void, disp: *mut u32) -> i32;
    fn RegOpenKeyExW(key: *mut core::ffi::c_void, sub: *const u16, options: u32, sam: u32, out: *mut *mut core::ffi::c_void) -> i32;
    fn RegQueryValueExW(key: *mut core::ffi::c_void, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, len: *mut u32) -> i32;
    fn RegSetValueExW(key: *mut core::ffi::c_void, name: *const u16, reserved: u32, kind: u32, data: *const u8, len: u32) -> i32;
    fn RegDeleteTreeW(key: *mut core::ffi::c_void, sub: *const u16) -> i32;
    fn RegCloseKey(key: *mut core::ffi::c_void) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
}
const HKCU: *mut core::ffi::c_void = 0x80000001usize as *mut core::ffi::c_void;
const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MoonBlox";

fn registry_install_location() -> Option<PathBuf> {
    unsafe {
        let mut key: *mut core::ffi::c_void = std::ptr::null_mut();
        if RegOpenKeyExW(HKCU, wide(UNINSTALL_KEY).as_ptr(), 0, 0x20019, &mut key) != 0 { return None; }
        let mut buf = [0u16; 32768];
        let mut len = (buf.len() * 2) as u32;
        let r = RegQueryValueExW(key, wide("InstallLocation").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), buf.as_mut_ptr() as *mut u8, &mut len);
        RegCloseKey(key);
        if r != 0 { return None; }
        let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
        if n == 0 { None } else { Some(PathBuf::from(String::from_utf16_lossy(&buf[..n]))) }
    }
}
fn installed_dir() -> PathBuf { registry_install_location().unwrap_or_else(default_dir) }
fn is_installed() -> bool { installed_dir().join("moonblox.exe").exists() }

fn registry_write(uninstaller: &PathBuf, dir: &PathBuf) {
    unsafe {
        let mut key: *mut core::ffi::c_void = std::ptr::null_mut();
        if RegCreateKeyExW(HKCU, wide(UNINSTALL_KEY).as_ptr(), 0, std::ptr::null(), 0, 0xF003F, std::ptr::null_mut(), &mut key, std::ptr::null_mut()) != 0 { return; }
        let set = |name: &str, value: &str| {
            let v = wide(value);
            RegSetValueExW(key, wide(name).as_ptr(), 0, 1, v.as_ptr() as *const u8, (v.len() * 2) as u32);
        };
        set("DisplayName", "MoonBlox (launcher de Roblox)");
        set("DisplayVersion", VERSION);
        set("Publisher", "SoyHckrcitoo");
        set("InstallLocation", &dir.to_string_lossy());
        set("DisplayIcon", &dir.join("moonblox.exe").to_string_lossy());
        set("UninstallString", &format!("\"{}\"", uninstaller.to_string_lossy()));
        let one: u32 = 1;
        RegSetValueExW(key, wide("NoModify").as_ptr(), 0, 4, &one as *const u32 as *const u8, 4);
        RegSetValueExW(key, wide("NoRepair").as_ptr(), 0, 4, &one as *const u32 as *const u8, 4);
        RegCloseKey(key);
    }
}
fn registry_delete() { unsafe { RegDeleteTreeW(HKCU, wide(UNINSTALL_KEY).as_ptr()); } }

fn chosen_dir(app: &App) -> PathBuf {
    app.option_data.get(app.selected).map(PathBuf::from).unwrap_or_else(default_dir)
}

fn install(app: &mut App) {
    app.busy = true;
    let dir = chosen_dir(app);
    let result = (|| -> Result<String, String> {
        app.step(&format!("Preparando la carpeta {}…", dir.display()), 12);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        app.step("Instalando MoonBlox…", 38);
        let exe = dir.join("moonblox.exe");
        fs::write(&exe, MOONBLOX_EXE).map_err(|e| e.to_string())?;
        app.step("Creando accesos directos en el Escritorio y el menú Inicio…", 62);
        create_shortcut(&desktop().join("MoonBlox.lnk"), &exe, "MoonBlox: launcher legit para Roblox (SoyHckrcitoo)");
        create_shortcut(&start_menu_programs().join("MoonBlox.lnk"), &exe, "MoonBlox: launcher legit para Roblox (SoyHckrcitoo)");
        app.step("Dejando listo el desinstalador…", 84);
        let uninstaller = dir.join("Desinstalar MoonBlox.exe");
        if let Ok(me) = std::env::current_exe() {
            if me != uninstaller { let _ = fs::copy(&me, &uninstaller); }
        }
        registry_write(&uninstaller, &dir);
        Ok(format!("¡Listo! MoonBlox está en {} — doble clic en el Escritorio y a jugar.", dir.display()))
    })();
    match result { Ok(m) => app.done(&m), Err(e) => app.fail(&format!("Algo falló: {e}")) }
}

fn delete_everything(app: &mut App) {
    app.busy = true;
    let dir = installed_dir();
    app.step("Borrando accesos directos…", 25);
    let _ = fs::remove_file(desktop().join("MoonBlox.lnk"));
    let _ = fs::remove_file(start_menu_programs().join("MoonBlox.lnk"));
    app.step("Quitando MoonBlox de Aplicaciones instaladas…", 50);
    registry_delete();
    app.step("Borrando los archivos de MoonBlox…", 75);
    let me = std::env::current_exe().unwrap_or_default();
    if me.starts_with(&dir) {
        // Copia temporal en %TEMP% que borra la carpeta y se marca para
        // autoborrado al reiniciar (sin cmd ni ventanas negras).
        let tmp = std::env::temp_dir().join("MoonBlox-Borrar.exe");
        if fs::copy(&me, &tmp).is_ok() {
            let _ = std::process::Command::new(&tmp)
                .arg("/borrar-final").arg(&dir)
                .spawn();
            app.done("Borrando MoonBlox… esta ventana se cerrará sola.");
            unsafe { Sleep(900); }
            std::process::exit(0);
        }
    }
    let _ = fs::remove_dir_all(&dir);
    app.done("MoonBlox borrado del todo. Roblox no se ha tocado.");
}

fn refresh_info(app: &mut App) {
    app.info_line = format!("Se instalará en: {}", chosen_dir(app).display());
}

fn on_click(app: &mut App, id: usize, hwnd: Hwnd) {
    match id {
        1 => install(app),
        2 => {
            if !is_installed() {
                app.status = "MoonBlox no está instalado en este PC.".into();
                app.progress = -1;
                return;
            }
            let dir = installed_dir();
            if confirm(hwnd, &format!("¿Seguro que quieres borrar MoonBlox de este PC?\n\nSe borrará de {} junto con sus accesos directos y su entrada en Aplicaciones instaladas. Roblox y tus juegos no se tocan.", dir.display()), "Borrar MoonBlox") {
                delete_everything(app);
            }
        }
        3 => open_url("https://discord.gg/N5BPNCdPkS"),
        1003 => {
            // "Elegir otra carpeta…"
            if let Some(picked) = pick_folder(hwnd, "Elige dónde instalar MoonBlox") {
                let dir = if picked.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("MoonBlox")).unwrap_or(false) {
                    picked
                } else { picked.join("MoonBlox") };
                if app.option_data.len() > 3 { app.option_data[3] = dir.to_string_lossy().into_owned(); }
                app.options[3] = format!("Otra carpeta: {}", dir.display());
            } else {
                app.selected = 0;
            }
            refresh_info(app);
        }
        1000..=1002 => refresh_info(app),
        _ => {}
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "/borrar-final") {
        unsafe { Sleep(700); }
        if let Some(dir) = args.get(pos + 1) {
            let _ = fs::remove_dir_all(dir);
        }
        if let Ok(me) = std::env::current_exe() {
            // Autoborrado al próximo reinicio, sin procesos de consola.
            unsafe { MoveFileExW(wide(&me.to_string_lossy()).as_ptr(), std::ptr::null(), 4); }
        }
        return;
    }
    let installed = is_installed();
    let current = installed_dir();
    let mut app = App::new(
        "MoonBlox",
        "El launcher legit de SoyHckrcitoo para Roblox: abre el Roblox oficial\ncon FPS desbloqueados y ajustes de rendimiento. Sin inyección.",
        vec![
            "FPS desbloqueados y FastFlags de rendimiento".into(),
            "Usa el Roblox oficial: tu cuenta va segura".into(),
            "Acceso directo en el Escritorio y el menú Inicio".into(),
            "Se borra del todo desde aquí o desde Aplicaciones".into(),
        ],
        Theme { bg_top: (0, 0, 0), bg_bottom: (0, 0, 0), accent_a: (0, 170, 150), accent_b: (37, 99, 235), card: (10, 14, 22), variant: 1 },
        "SoyHckrcitoo  •  Launcher legit e independiente, sin Bloxstrap/Lucy's  •  Sin administrador",
        on_click,
    );
    app.selector_label = "¿Dónde quieres instalar MoonBlox?".into();
    app.options_top = 348;
    app.options = vec![
        format!("Recomendada: {}", default_dir().display()),
        format!("Escritorio: {}", desktop().join("MoonBlox").display()),
        format!("Documentos: {}", documents().join("MoonBlox").display()),
        "Elegir otra carpeta…".into(),
    ];
    app.option_data = vec![
        default_dir().to_string_lossy().into_owned(),
        desktop().join("MoonBlox").to_string_lossy().into_owned(),
        documents().join("MoonBlox").to_string_lossy().into_owned(),
        default_dir().to_string_lossy().into_owned(),
    ];
    // Si ya está instalado en una ruta, preseleccionarla.
    for (i, d) in app.option_data.iter().enumerate() {
        if PathBuf::from(d) == current { app.selected = i; break; }
    }
    refresh_info(&mut app);
    app.add_button(1, if installed { "Reinstalar / actualizar MoonBlox" } else { "Instalar MoonBlox" }, BtnKind::Primary, 48, 548, 684, 56);
    app.add_button(2, "Borrar MoonBlox del PC", BtnKind::Danger, 48, 616, 684, 48);
    app.add_button(3, "Únete a mi Discord", BtnKind::Ghost, 262, 672, 256, 34);
    app.status = if installed {
        format!("MoonBlox ya está instalado en {}. Puedes actualizarlo o borrarlo.", current.display())
    } else {
        "Elige carpeta y pulsa «Instalar MoonBlox».".into()
    };
    run(app, "MoonBlox — Instalador", 780, 800);
}
