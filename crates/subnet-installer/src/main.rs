#![windows_subsystem = "windows"]
//! SUBNET installer: puts SUBNET.exe into the user's program folder, adds
//! shortcuts and an uninstall entry. Run with --uninstall to remove it again.

use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use slint::ComponentHandle;

slint::include_modules!();

static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.exe"));
const NO_WINDOW: u32 = 0x0800_0000;
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SUBNET";
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

fn env_dir(var: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn install_dir() -> PathBuf {
    env_dir("LOCALAPPDATA").join("Programs").join("SUBNET")
}

fn start_menu_link() -> PathBuf {
    env_dir("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs\SUBNET.lnk")
}

fn desktop_link() -> PathBuf {
    env_dir("USERPROFILE").join("Desktop").join("SUBNET.lnk")
}

fn quiet(cmd: &mut Command) -> bool {
    cmd.creation_flags(NO_WINDOW).status().map(|s| s.success()).unwrap_or(false)
}

fn reg_set(key: &str, name: &str, kind: &str, value: &str) {
    quiet(Command::new("reg").args(["add", key, "/v", name, "/t", kind, "/d", value, "/f"]));
}

fn shortcut(link: &Path, target: &Path, dir: &Path) -> bool {
    let ps = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.IconLocation='{},0';$s.Description='SUBNET';$s.Save()",
        link.display().to_string().replace('\'', "''"),
        target.display().to_string().replace('\'', "''"),
        dir.display().to_string().replace('\'', "''"),
        target.display().to_string().replace('\'', "''"),
    );
    quiet(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &ps]))
}

struct Choice {
    desktop: bool,
    start_menu: bool,
    autostart: bool,
}

fn install(choice: &Choice, step: impl Fn(f32, &str)) -> Result<PathBuf, String> {
    if PAYLOAD.is_empty() {
        return Err("Dieser Installer ist leer. Lade ihn neu herunter.".into());
    }
    let dir = install_dir();
    step(0.1, "Ordner wird angelegt");
    fs::create_dir_all(&dir).map_err(|_| "Der Ordner konnte nicht angelegt werden.")?;
    let exe = dir.join("SUBNET.exe");
    step(0.3, "SUBNET wird kopiert");
    let mut tries = 0;
    loop {
        match fs::write(&exe, PAYLOAD) {
            Ok(()) => break,
            Err(_) if tries < 6 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(500));
            }
            Err(_) => return Err("SUBNET läuft gerade noch. Schließ es (auch unten rechts im Infobereich) und versuch es nochmal.".into()),
        }
    }
    step(0.55, "Deinstallation wird vorbereitet");
    if let Ok(me) = std::env::current_exe() {
        let un = dir.join("Deinstallieren.exe");
        if me != un {
            let _ = fs::copy(&me, &un);
        }
    }
    step(0.7, "Verknüpfungen werden erstellt");
    if choice.start_menu {
        shortcut(&start_menu_link(), &exe, &dir);
    }
    if choice.desktop {
        shortcut(&desktop_link(), &exe, &dir);
    }
    step(0.85, "SUBNET wird bei Windows eingetragen");
    let un = dir.join("Deinstallieren.exe");
    reg_set(UNINSTALL_KEY, "DisplayName", "REG_SZ", "SUBNET");
    reg_set(UNINSTALL_KEY, "DisplayVersion", "REG_SZ", env!("CARGO_PKG_VERSION"));
    reg_set(UNINSTALL_KEY, "Publisher", "REG_SZ", "SUBNET");
    reg_set(UNINSTALL_KEY, "DisplayIcon", "REG_SZ", &format!("{},0", exe.display()));
    reg_set(UNINSTALL_KEY, "InstallLocation", "REG_SZ", &dir.display().to_string());
    reg_set(UNINSTALL_KEY, "UninstallString", "REG_SZ", &format!("\"{}\" --uninstall", un.display()));
    reg_set(UNINSTALL_KEY, "NoModify", "REG_DWORD", "1");
    reg_set(UNINSTALL_KEY, "NoRepair", "REG_DWORD", "1");
    if choice.autostart {
        reg_set(RUN_KEY, "SUBNET", "REG_SZ", &format!("\"{}\" --minimized", exe.display()));
    }
    step(1.0, "Alles bereit. Deine Daten bleiben in deinem Benutzerordner.");
    Ok(exe)
}

/// Removes the program, shortcuts and entries. Chats and accounts in
/// %APPDATA%\net.subnet.desktop stay, so a reinstall finds them again.
fn uninstall() {
    let dir = install_dir();
    let _ = fs::remove_file(start_menu_link());
    let _ = fs::remove_file(desktop_link());
    quiet(Command::new("reg").args(["delete", UNINSTALL_KEY, "/f"]));
    quiet(Command::new("reg").args(["delete", RUN_KEY, "/v", "SUBNET", "/f"]));
    let _ = fs::remove_file(dir.join("SUBNET.exe"));
    // The uninstaller cannot delete itself while it runs: let cmd finish the job.
    let script = format!("ping 127.0.0.1 -n 3 > nul & rmdir /s /q \"{}\"", dir.display());
    let _ = Command::new("cmd").args(["/c", &script]).creation_flags(NO_WINDOW).spawn();
}

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().any(|a| a == "--uninstall") {
        uninstall();
        return Ok(());
    }
    let ui = Installer::new()?;
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_folder(install_dir().display().to_string().into());
    {
        let w = ui.as_weak();
        ui.on_drag(move || {
            use slint::winit_030::WinitWindowAccessor;
            if let Some(ui) = w.upgrade() {
                ui.window().with_winit_window(|win| {
                    let _ = win.drag_window();
                });
            }
        });
    }
    ui.on_quit_app(|| {
        let _ = slint::quit_event_loop();
    });
    {
        let w = ui.as_weak();
        ui.on_launch(move || {
            let _ = Command::new(install_dir().join("SUBNET.exe")).spawn();
            if let Some(ui) = w.upgrade() {
                let _ = ui.hide();
            }
            let _ = slint::quit_event_loop();
        });
    }
    {
        let w = ui.as_weak();
        ui.on_install(move || {
            let Some(ui) = w.upgrade() else { return };
            ui.set_phase("working".into());
            ui.set_progress(0.02);
            let choice = Choice { desktop: ui.get_desktop(), start_menu: ui.get_start_menu(), autostart: ui.get_autostart() };
            let w2 = ui.as_weak();
            std::thread::spawn(move || {
                let w3 = w2.clone();
                let result = install(&choice, move |p, s| {
                    let (w, s) = (w3.clone(), s.to_string());
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = w.upgrade() {
                            ui.set_progress(p);
                            ui.set_status(s.into());
                        }
                    });
                    std::thread::sleep(Duration::from_millis(180));
                });
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = w2.upgrade() else { return };
                    match result {
                        Ok(_) => ui.set_phase("done".into()),
                        Err(e) => {
                            ui.set_phase("failed".into());
                            ui.set_status(e.into());
                        }
                    }
                });
            });
        });
    }
    ui.run()
}
