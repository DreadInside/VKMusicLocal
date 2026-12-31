#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! VK Music Local — локальный музыкальный сервер с веб-интерфейсом в стиле VK
//! и десктоп-лаунчером (Rust, eframe/egui, один исполняемый файл).

mod albums;
mod app;
mod config;
mod icons;
mod inner;
mod library;
mod server;
mod shared;
mod tls;
mod util;

use std::sync::Arc;

fn main() {
    // Служебный режим: `VKMusicLocal.exe --export-certs <папка>` — выгрузить вшитые TLS-материалы
    // (ca.crt, server.crt/key, client.crt/key, inner.key, client-bundle.txt) без запуска GUI.
    {
        let args: Vec<String> = std::env::args().collect();
        if let Some(i) = args.iter().position(|a| a == "--export-certs") {
            let Some(dir) = args.get(i + 1) else {
                eprintln!("Укажите папку: VKMusicLocal.exe --export-certs <папка>");
                std::process::exit(1);
            };
            let dir = std::path::PathBuf::from(dir);
            match tls::export_certs(&dir) {
                Ok(()) => {
                    println!("TLS-материалы в {}", dir.display());
                    return;
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        }
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("VK Music Local")
            .with_inner_size([600.0, 700.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(Arc::new(icons::make_icon_data(64))),
        centered: true,
        ..Default::default()
    };

    let result = eframe::run_native(
        "VK Music Local",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    );
    if let Err(err) = result {
        rfd::MessageDialog::new()
            .set_title("VK Music Local")
            .set_description(format!("Не удалось запустить приложение: {err}"))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
