//! Иконка приложения (трей и окно) рисуется программно — без внешних файлов.
//! Код отрисовки общий с `build.rs` (см. `icon_art.rs`).

include!("icon_art.rs");

pub fn make_icon_data(size: usize) -> egui::IconData {
    egui::IconData { rgba: make_icon_rgba(size), width: size as u32, height: size as u32 }
}

pub fn make_tray_icon() -> Option<tray_icon::Icon> {
    let size = 32usize;
    tray_icon::Icon::from_rgba(make_icon_rgba(size), size as u32, size as u32).ok()
}
