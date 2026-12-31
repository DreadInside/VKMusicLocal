//! Сборка ресурса Windows: иконка `.ico` + VERSIONINFO для `VKMusicLocal.exe`.
//! Арт иконки берётся из `src/icon_art.rs` (тот же код, что рисует иконку окна и трея).

use std::path::{Path, PathBuf};
use std::process::Command;

include!("src/icon_art.rs");

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon_art.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = match std::env::var("OUT_DIR") {
        Ok(d) => PathBuf::from(d),
        Err(_) => return,
    };
    let ico_path = out_dir.join("icon.ico");
    if let Err(e) = std::fs::write(&ico_path, make_ico()) {
        println!("cargo:warning=не удалось записать icon.ico: {e}");
        return;
    }
    let rc_path = out_dir.join("app.rc");
    if let Err(e) = std::fs::write(&rc_path, rc_source()) {
        println!("cargo:warning=не удалось записать app.rc: {e}");
        return;
    }

    let Some(rc_exe) = find_rc() else {
        println!("cargo:warning=rc.exe не найден — exe соберётся без иконки и версии");
        return;
    };
    let res_path = out_dir.join("app.res");
    let status = Command::new(&rc_exe)
        .current_dir(&out_dir)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status();
    match status {
        Ok(s) if s.success() && res_path.is_file() => {
            println!("cargo:rustc-link-arg-bins={}", res_path.display());
        }
        Ok(s) => println!("cargo:warning=rc.exe завершился с кодом {s} — exe без иконки"),
        Err(e) => println!("cargo:warning=не удалось запустить rc.exe: {e}"),
    }
}

fn rc_source() -> String {
    let mut v = VERSION.split('.');
    let major = v.next().and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
    let minor = v.next().and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
    let patch = v.next().and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
    let ver_num = format!("{major},{minor},{patch},0");
    let ver_str = format!("{major}.{minor}.{patch}");
    format!(
        "#pragma code_page(65001)\n\
         1 ICON \"icon.ico\"\n\
         \n\
         1 VERSIONINFO\n\
         FILEVERSION {ver_num}\n\
         PRODUCTVERSION {ver_num}\n\
         FILEFLAGSMASK 0x3fL\n\
         FILEFLAGS 0x0L\n\
         FILEOS 0x40004L\n\
         FILETYPE 0x1L\n\
         FILESUBTYPE 0x0L\n\
         BEGIN\n\
         \x20   BLOCK \"StringFileInfo\"\n\
         \x20   BEGIN\n\
         \x20       BLOCK \"040904b0\"\n\
         \x20       BEGIN\n\
         \x20           VALUE \"CompanyName\", \"VK Music Local\"\n\
         \x20           VALUE \"FileDescription\", \"VK Music Local — локальный музыкальный сервер с веб-плеером\"\n\
         \x20           VALUE \"FileVersion\", \"{ver_str}\"\n\
         \x20           VALUE \"InternalName\", \"VKMusicLocal\"\n\
         \x20           VALUE \"OriginalFilename\", \"VKMusicLocal.exe\"\n\
         \x20           VALUE \"ProductName\", \"VK Music Local\"\n\
         \x20           VALUE \"ProductVersion\", \"{ver_str}\"\n\
         \x20       END\n\
         \x20   END\n\
         \x20   BLOCK \"VarFileInfo\"\n\
         \x20   BEGIN\n\
         \x20       VALUE \"Translation\", 0x0409, 1200\n\
         \x20   END\n\
         END\n"
    )
}

/// Ищет `rc.exe`: переменная `RC` → `PATH` → Windows Kits (`x64`/`x86`/`arm64`, свежие версии первыми).
fn find_rc() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RC") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(paths) = std::env::var("PATH") {
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join("rc.exe");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => "x64",
    };
    let kits = Path::new("C:\\Program Files (x86)\\Windows Kits\\10\\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(kits)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    for ver in versions.iter().rev() {
        let cand = ver.join(arch).join("rc.exe");
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}
