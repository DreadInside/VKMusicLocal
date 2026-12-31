//! Десктоп-лаунчер (eframe/egui) в светлом VK-стиле: настройки, запуск сервера, трей.

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use eframe::egui;
use egui::{Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Margin, Response, RichText, Sense, Stroke, Ui, Vec2};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::config::{self, Config};
use crate::icons;
use crate::server::{self, ServerHandle};
use crate::shared::{ScanSummary, Shared};

const PAGE_BG: Color32 = Color32::from_rgb(0xED, 0xEE, 0xF0);
const CARD_BG: Color32 = Color32::from_rgb(255, 255, 255);
const FIELD_BG: Color32 = Color32::from_rgb(0xF2, 0xF3, 0xF5);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(0, 0, 0);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x81, 0x8C, 0x99);
const ACCENT: Color32 = Color32::from_rgb(0x26, 0x88, 0xEB);
const ACCENT_HOVER: Color32 = Color32::from_rgb(0x1F, 0x7A, 0xD6);
const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x1A, 0x6C, 0xBD);
const LINK: Color32 = Color32::from_rgb(0x2D, 0x81, 0xE0);
const SECONDARY_BG: Color32 = Color32::from_rgb(0xE5, 0xEB, 0xF1);
const SECONDARY_HOVER: Color32 = Color32::from_rgb(0xD6, 0xE0, 0xEA);
const SECONDARY_PRESSED: Color32 = Color32::from_rgb(0xC7, 0xD4, 0xE1);
const DISABLED_BG: Color32 = Color32::from_rgb(0xE3, 0xE6, 0xEA);
const DISABLED_TEXT: Color32 = Color32::from_rgb(0xA9, 0xB2, 0xBC);
const DANGER: Color32 = Color32::from_rgb(0xE6, 0x46, 0x46);
const DANGER_HOVER: Color32 = Color32::from_rgb(0xCF, 0x39, 0x39);
const DANGER_PRESSED: Color32 = Color32::from_rgb(0xB5, 0x2F, 0x2F);
const SUCCESS: Color32 = Color32::from_rgb(0x4B, 0xB3, 0x4B);
const SUCCESS_TEXT: Color32 = Color32::from_rgb(0x2E, 0x8B, 0x3E);
const VK_BLUE: Color32 = Color32::from_rgb(0x00, 0x77, 0xFF);

const CARD_W: f32 = 560.0;

#[derive(Clone, Copy, PartialEq)]
enum StatusKind {
    Info,
    Ok,
    Error,
}

enum ScanMsg {
    Done(ScanSummary),
}

pub fn fam_bold() -> FontFamily {
    FontFamily::Name(Arc::from("bold"))
}

pub fn fam_semibold() -> FontFamily {
    FontFamily::Name(Arc::from("semibold"))
}

pub fn f_prop(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn f_bold(size: f32) -> FontId {
    FontId::new(size, fam_bold())
}

pub fn f_sb(size: f32) -> FontId {
    FontId::new(size, fam_semibold())
}

pub struct App {
    /// Tokio runtime; `None` только после начала выхода (см. `request_quit`).
    rt: Option<tokio::runtime::Runtime>,
    shared: Arc<Shared>,
    config_path: PathBuf,
    config: Config,
    local_ips: Vec<Ipv4Addr>,
    server: Option<ServerHandle>,
    tray: Option<TrayIcon>,
    toggle_item: Option<MenuItem>,
    scanning: bool,
    scan_tx: Sender<ScanMsg>,
    scan_rx: Receiver<ScanMsg>,
    last_scanned_dir: String,
    status: String,
    status_kind: StatusKind,
    tray_hint_shown: bool,
    /// Явный флаг «выходим»: крестик и штатное закрытие окна больше не перехватываются.
    force_exit: bool,
    /// Флаг для фонового сторожа трея: `false` — пора завершать поток.
    running: Arc<AtomicBool>,
    copied_at: Option<std::time::Instant>,
    tray_rx: Receiver<TrayCmd>,
    /// HWND главного окна: нужен, чтобы будить скрытое в трее окно (см. `wake_window`).
    hwnd: Arc<AtomicIsize>,
    /// HWND окна-владельца иконки трея (для фонового сторожа), 0 — иконки нет.
    tray_hwnd: Arc<AtomicIsize>,
    /// Последний текст подсказки трея (для восстановления после пересоздания).
    tray_tip: String,
    /// Масштаб интерфейса, уже применённый к окну (подстраивается под размер экрана).
    applied_scale: f32,
    /// Последняя запрошенная логическая высота окна (под содержимое карточки).
    requested_h: f32,
    /// Окно «Ключ доступа» (отдельное подменю): открыто ли, текст поля и сообщение под ним.
    key_window_open: bool,
    key_edit: String,
    key_msg: String,
    key_msg_ok: bool,
}

/// Команды из трея, которые обрабатываются в потоке GUI.
enum TrayCmd {
    Show,
    Toggle,
    Quit,
    /// Фоновый сторож не нашёл иконку в трее — пересоздать.
    RecreateTray,
}

/// Буквенный локальный адрес для браузера на этом же ПК (loopback HTTP).
fn local_url(port: u16) -> String {
    format!("http://vk.localhost:{port}/")
}

/// Нужный масштаб интерфейса по размеру экрана: окно логически 600×770,
/// на маленьких экранах (ноутбуки, 1366×768 и т.п.) всё пропорционально уменьшается.
const WIN_W: f32 = 600.0;
const WIN_H: f32 = 700.0;

fn wanted_scale(screen_in_points: egui::Vec2) -> f32 {
    let s = (screen_in_points.x / 640.0).min(screen_in_points.y / 800.0);
    s.clamp(0.62, 1.25)
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);

        let app_dir = config::app_dir();
        let config_path = config::config_path(&app_dir);
        let config = Config::load_or_init(&config_path);
        let shared = Arc::new(Shared::new(&app_dir));
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("не удалось создать tokio runtime");

        let mut local_ips = config::local_ipv4s();
        if let Ok(ip) = config.ip.parse::<Ipv4Addr>() {
            if !local_ips.contains(&ip) {
                local_ips.insert(0, ip);
            }
        }

        let (tray, toggle_item) = create_tray("Запустить сервер", "VK Music Local — сервер остановлен");
        let (scan_tx, scan_rx) = channel();
        let (tray_tx, tray_rx) = channel::<TrayCmd>();
        let hwnd = Arc::new(AtomicIsize::new(0));
        let tray_hwnd = Arc::new(AtomicIsize::new(tray.as_ref().map(|t| t.window_handle() as isize).unwrap_or(0)));
        let running = Arc::new(AtomicBool::new(true));
        start_tray_listeners(tray_tx.clone(), cc.egui_ctx.clone(), hwnd.clone());
        start_tray_watchdog(tray_tx, cc.egui_ctx.clone(), hwnd.clone(), tray_hwnd.clone(), running.clone());

        let mut app = App {
            rt: Some(rt),
            shared,
            config_path,
            config,
            local_ips,
            server: None,
            tray,
            toggle_item,
            scanning: false,
            scan_tx,
            scan_rx,
            last_scanned_dir: String::new(),
            status: String::new(),
            status_kind: StatusKind::Info,
            tray_hint_shown: false,
            force_exit: false,
            running,
            copied_at: None,
            tray_rx,
            hwnd,
            tray_hwnd,
            tray_tip: "VK Music Local — сервер остановлен".to_string(),
            applied_scale: 1.0,
            requested_h: 0.0,
            key_window_open: false,
            key_edit: String::new(),
            key_msg: String::new(),
            key_msg_ok: false,
        };

        if app.config.music_dir.trim().is_empty() {
            app.set_status("Укажите папку с музыкой и нажмите «Запустить сервер»", StatusKind::Info);
        } else if Path::new(app.config.music_dir.trim()).is_dir() {
            app.start_scan();
        } else {
            app.set_status(format!("Папка с музыкой не найдена: {}", app.config.music_dir), StatusKind::Error);
        }
        if app.config.autostart && !app.config.music_dir.trim().is_empty() && Path::new(app.config.music_dir.trim()).is_dir() {
            let ctx = cc.egui_ctx.clone();
            app.start_server(&ctx);
        }
        app
    }

    fn set_status(&mut self, text: impl Into<String>, kind: StatusKind) {
        self.status = text.into();
        self.status_kind = kind;
    }

    fn save_config(&self) {
        let _ = self.config.save(&self.config_path);
    }

    fn start_scan(&mut self) {
        let dir_str = self.config.music_dir.trim().to_string();
        if dir_str.is_empty() {
            self.set_status("Сначала укажите папку с музыкой", StatusKind::Info);
            return;
        }
        if self.scanning {
            return;
        }
        let dir = PathBuf::from(&dir_str);
        if !dir.is_dir() {
            self.last_scanned_dir.clear();
            self.set_status(format!("Папка не найдена: {dir_str}"), StatusKind::Error);
            return;
        }
        self.scanning = true;
        self.last_scanned_dir = dir_str.clone();
        self.set_status("Сканирование библиотеки…", StatusKind::Info);
        let shared = self.shared.clone();
        let tx = self.scan_tx.clone();
        std::thread::spawn(move || {
            shared.prepare_dir(&dir);
            let summary = shared.rescan(&dir);
            let _ = tx.send(ScanMsg::Done(summary));
        });
    }

    fn server_url(&self) -> Option<String> {
        self.server.as_ref().map(|h| local_url(h.addr.port()))
    }

    fn start_server(&mut self, ctx: &egui::Context) {
        if self.server.is_some() {
            return;
        }
        let ip: Ipv4Addr = match self.config.ip.trim().parse() {
            Ok(ip) => ip,
            Err(_) => {
                self.set_status(format!("Некорректный IP-адрес: «{}»", self.config.ip), StatusKind::Error);
                return;
            }
        };
        if self.config.port == 0 {
            self.set_status("Укажите порт в диапазоне 1–65535", StatusKind::Error);
            return;
        }
        if self.config.https_port == 0 {
            self.set_status("Укажите HTTPS-порт в диапазоне 1–65535", StatusKind::Error);
            return;
        }
        let dir_str = self.config.music_dir.trim().to_string();
        if dir_str.is_empty() || !Path::new(&dir_str).is_dir() {
            self.set_status("Укажите существующую папку с музыкой", StatusKind::Error);
            return;
        }
        self.save_config();
        if self.last_scanned_dir != dir_str && !self.scanning {
            self.start_scan();
        }
        let Some(rt) = self.rt.as_ref() else {
            return;
        };
        match server::start_server(rt.handle(), self.shared.clone(), ip, self.config.port, self.config.https_port) {
            Ok(handle) => {
                let url = local_url(handle.addr.port());
                let client = format!("https://{}", handle.public_addr);
                self.server = Some(handle);
                self.set_status(format!("Сервер запущен: {url} (клиент: {client})"), StatusKind::Ok);
                self.update_tray();
            }
            Err(e) => {
                self.server = None;
                self.set_status(e, StatusKind::Error);
            }
        }
        ctx.request_repaint();
    }

    fn stop_server(&mut self, ctx: &egui::Context) {
        if let Some(handle) = self.server.take() {
            let addr = handle.addr;
            handle.stop();
            self.set_status(format!("Сервер остановлен ({addr})"), StatusKind::Info);
            self.update_tray();
            ctx.request_repaint();
        }
    }

    fn toggle_server(&mut self, ctx: &egui::Context) {
        if self.server.is_some() {
            self.stop_server(ctx);
        } else {
            self.start_server(ctx);
        }
    }

    fn tray_tip_for_state(&self) -> String {
        match &self.server {
            Some(h) => format!("VK Music Local — работает: {} (клиент: https://{})", local_url(h.addr.port()), h.public_addr),
            None => "VK Music Local — сервер остановлен".to_string(),
        }
    }

    fn update_tray(&mut self) {
        let tip = self.tray_tip_for_state();
        self.tray_tip = tip.clone();
        if let Some(tray) = &self.tray {
            let _ = tray.set_tooltip(Some(tip.as_str()));
        }
        if let Some(item) = &self.toggle_item {
            item.set_text(if self.server.is_some() { "Остановить сервер" } else { "Запустить сервер" });
        }
    }

    /// Пересоздаёт иконку трея с меню, подсказкой и текущим текстом переключателя сервера.
    fn recreate_tray(&mut self, reason: &str) {
        self.tray_hwnd.store(0, Ordering::Relaxed);
        self.tray = None;
        self.toggle_item = None;
        let toggle_text = if self.server.is_some() { "Остановить сервер" } else { "Запустить сервер" };
        let (tray, toggle_item) = create_tray(toggle_text, &self.tray_tip);
        if let Some(t) = &tray {
            self.tray_hwnd.store(t.window_handle() as isize, Ordering::Relaxed);
        }
        self.tray = tray;
        self.toggle_item = toggle_item;
        self.update_tray();
        self.set_status(reason, StatusKind::Info);
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        // Напоминаем, что приложение осталось в трее (значок может быть в переполнении).
        #[cfg(windows)]
        if let Some(tray) = &self.tray {
            tray_win::show_balloon(tray.window_handle());
        }
        if !self.tray_hint_shown {
            self.tray_hint_shown = true;
            self.set_status("Приложение свёрнуто в трей и продолжает работать в фоне", StatusKind::Info);
            ctx.request_repaint();
        }
    }

    /// Наличие иконки приложения в трее (объект есть и оболочка её видит).
    fn tray_icon_present(&self) -> bool {
        let Some(tray) = &self.tray else {
            return false;
        };
        #[cfg(windows)]
        {
            tray_win::is_present(tray.window_handle())
        }
        #[cfg(not(windows))]
        {
            let _ = tray;
            true
        }
    }

    /// Полный выход из приложения (в т.ч. «Выход» в меню трея при скрытом окне).
    ///
    /// Важно: не полагаемся на `ViewportCommand::Close` — eframe применяет его только
    /// на следующем кадре, а скрытое окно на Windows 10 кадра не получает (иконка уже
    /// удалена, процесс висит). Поэтому явно освобождаем ресурсы и завершаем процесс.
    fn request_quit(&mut self, ctx: &egui::Context) {
        if self.force_exit {
            return;
        }
        self.force_exit = true;

        // 1. Останавливаем фоновые задачи: сторож трея и HTTP-сервер.
        self.running.store(false, Ordering::Relaxed);
        if let Some(handle) = self.server.take() {
            handle.stop();
        }

        // 2. Уничтожаем иконку трея: Drop у TrayIcon вызывает Shell_NotifyIcon(NIM_DELETE)
        //    и DestroyWindow скрытого окна трея.
        self.tray_hwnd.store(0, Ordering::Relaxed);
        self.tray = None;
        self.toggle_item = None;

        // 3. Освобождаем tokio runtime (потоки сканирования и трея — фоновые, detached).
        if let Some(rt) = self.rt.take() {
            rt.shutdown_background();
        }

        // 4. Завершаем процесс: ресурсы уже освобождены, цикл сообщений GUI не нужен.
        let _ = ctx;
        std::process::exit(0);
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(cmd) = self.tray_rx.try_recv() {
            match cmd {
                TrayCmd::Show => self.show_window(ctx),
                TrayCmd::Toggle => self.toggle_server(ctx),
                TrayCmd::Quit => self.request_quit(ctx),
                TrayCmd::RecreateTray => self.recreate_tray("Иконка трея была потеряна — восстановлена"),
            }
        }
        while let Ok(msg) = self.scan_rx.try_recv() {
            match msg {
                ScanMsg::Done(summary) => {
                    self.scanning = false;
                    let summary_text = format!(
                        "Библиотека готова: {} {}, {} {} ({:.1} с)",
                        summary.tracks,
                        plural(summary.tracks as u64, "трек", "трека", "треков"),
                        summary.albums,
                        plural(summary.albums as u64, "альбом", "альбома", "альбомов"),
                        summary.duration_ms as f64 / 1000.0
                    );
                    if let Some(first_err) = &summary.first_error {
                        self.set_status(format!("{summary_text}. Замечание: {first_err}"), StatusKind::Info);
                    } else {
                        self.set_status(summary_text, StatusKind::Ok);
                    }
                    // Папку могли поменять, пока шло сканирование.
                    let cfg_dir = self.config.music_dir.trim().to_string();
                    if summary.music_dir != cfg_dir && !cfg_dir.is_empty() && Path::new(&cfg_dir).is_dir() {
                        self.start_scan();
                    }
                }
            }
        }
    }

    // ---------- Отрисовка ----------

    fn draw(&mut self, ctx: &egui::Context, skip_fit: bool) {
        // Карточка по центру; высота окна подгоняется под её содержимое, чтобы серый фон
        // со всех сторон был одинаковым (отступ 18 logical px).
        let card_w = (ctx.screen_rect().width() - 36.0).min(CARD_W);
        let mut card_h = 0.0;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PAGE_BG).inner_margin(Margin::same(18)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let resp = egui::Frame::new()
                        .fill(CARD_BG)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::same(24))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(card_w - 48.0);
                                self.card_ui(ui, ctx);
                            });
                        });
                    card_h = resp.response.rect.height();
                });
            });
        if !skip_fit && card_h > 0.0 {
            let desired_h = (card_h + 36.0).clamp(120.0, 1400.0);
            if (desired_h - self.requested_h).abs() > 0.5 {
                self.requested_h = desired_h;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(WIN_W, desired_h)));
                ctx.request_repaint();
            }
        }
    }

    fn card_ui(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let running = self.server.is_some();
        let full_w = ui.available_width();

        self.header_ui(ui, running);
        ui.add_space(18.0);

        // IP, затем два порта: локальный (браузер на ПК) и клиентский (HTTPS для Android)
        let gap = 10.0;
        field_label(ui, "IP-адрес сервера");
        self.ip_combo_ui(ui, full_w, !running);
        ui.add_space(10.0);
        let half_w = (full_w - gap) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.vertical(|ui| {
                ui.set_width(half_w);
                field_label(ui, "Порт локальный (браузер)");
                self.port_field_ui(ui, half_w, !running, false);
            });
            ui.vertical(|ui| {
                ui.set_width(half_w);
                field_label(ui, "Порт клиента (HTTPS)");
                self.port_field_ui(ui, half_w, !running, true);
            });
        });
        ui.add_space(12.0);

        // Папка с музыкой
        field_label(ui, "Папка с музыкой");
        let browse_w = 96.0;
        let path_w = full_w - browse_w - gap;
        let mut pick_folder = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            self.path_field_ui(ui, path_w, !running);
            if vk_button(ui, "Обзор…", browse_w, 38.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, !running, f_sb(14.0)).clicked() {
                pick_folder = true;
            }
        });
        if pick_folder && !running {
            if let Some(dir) = rfd::FileDialog::new().set_title("Выберите папку с музыкой").pick_folder() {
                let picked = dir.to_string_lossy().to_string();
                if picked != self.config.music_dir {
                    self.config.music_dir = picked;
                    self.save_config();
                    if !self.scanning {
                        self.start_scan();
                    }
                }
            }
        }
        ui.add_space(16.0);

        // Кнопки управления
        let btn_w = (full_w - gap) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let start_resp = if running {
                vk_button(ui, "Остановить сервер", btn_w, 42.0, DANGER, DANGER_HOVER, DANGER_PRESSED, Color32::WHITE, true, f_sb(15.0))
            } else {
                vk_button(ui, "Запустить сервер", btn_w, 42.0, ACCENT, ACCENT_HOVER, ACCENT_PRESSED, Color32::WHITE, true, f_sb(15.0))
            };
            if start_resp.clicked() {
                if running {
                    self.stop_server(ctx);
                } else {
                    self.start_server(ctx);
                }
            }
            let open_resp = vk_button(
                ui,
                "Открыть в браузере",
                btn_w,
                42.0,
                SECONDARY_BG,
                SECONDARY_HOVER,
                SECONDARY_PRESSED,
                LINK,
                running,
                f_sb(15.0),
            );
            if open_resp.clicked() {
                if let Some(url) = self.server_url() {
                    let _ = webbrowser::open(&url);
                }
            }
        });

        // Ключ доступа для Android-клиента: отдельное окно (подменю) с полем-ключом,
        // кнопками «Сгенерировать ключ», «Копировать», «Сбросить» и «Сохранить и применить».
        ui.add_space(10.0);
        let mut open_key = false;
        ui.horizontal(|ui| {
            if vk_button(ui, "Ключ доступа для Android…", full_w, 36.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, true, f_sb(14.0)).clicked() {
                open_key = true;
            }
        });
        if open_key {
            self.key_edit = config::effective_access_key(&self.config);
            self.key_msg.clear();
            self.key_msg_ok = false;
            self.key_window_open = true;
        }

        // Адрес и копирование (только когда сервер работает)
        let mut copy_clicked = false;
        if let Some(url) = self.server_url() {
            ui.add_space(14.0);
            egui::Frame::new()
                .fill(FIELD_BG)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 11))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Адрес в браузере").font(f_prop(12.0)).color(TEXT_SECONDARY));
                            ui.add_space(1.0);
                            ui.add(egui::Label::new(RichText::new(&url).font(f_sb(16.0)).color(LINK)).selectable(true));
                            ui.add_space(1.0);
                            let pub_addr = self.server.as_ref().map(|h| h.public_addr.to_string()).unwrap_or_default();
                            let hint = format!("Браузер этого ПК — по локальному адресу. Для Android-клиента: https://{pub_addr}");
                            ui.label(RichText::new(hint).font(f_prop(12.0)).color(TEXT_SECONDARY));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let just_copied = self.copied_at.map(|t| t.elapsed().as_secs_f32() < 1.6).unwrap_or(false);
                            let label = if just_copied { "Скопировано" } else { "Копировать" };
                            if vk_button(ui, label, 104.0, 34.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, true, f_sb(13.0)).clicked() {
                                copy_clicked = true;
                            }
                        });
                    });
                });
            if copy_clicked {
                ctx.copy_text(url);
                self.copied_at = Some(std::time::Instant::now());
            }
            if self.copied_at.map(|t| t.elapsed().as_secs_f32() > 1.6).unwrap_or(false) {
                self.copied_at = None;
            }
        }

        // Статистика библиотеки
        ui.add_space(14.0);
        let (tracks_n, albums_n) = self.shared.stats();
        let mut rescan_clicked = false;
        ui.horizontal(|ui| {
            if self.scanning {
                ui.add(egui::Spinner::new().size(14.0).color(ACCENT));
                ui.label(RichText::new("Сканирование…").font(f_prop(13.0)).color(TEXT_SECONDARY));
            } else if tracks_n == 0 && albums_n == 0 && !self.config.music_dir.trim().is_empty() {
                ui.label(RichText::new("Библиотека пуста").font(f_prop(13.0)).color(TEXT_SECONDARY));
            } else {
                ui.label(
                    RichText::new(format!("Треков: {tracks_n}  ·  Альбомов: {albums_n}"))
                        .font(f_prop(13.0))
                        .color(TEXT_SECONDARY),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let enabled = !self.scanning && !running;
                if vk_button(ui, "Обновить библиотеку", 168.0, 30.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, enabled, f_sb(12.5)).clicked() {
                    rescan_clicked = true;
                }
            });
        });
        if rescan_clicked {
            self.start_scan();
        }

        // Статусное сообщение
        if !self.status.is_empty() {
            ui.add_space(8.0);
            let color = match self.status_kind {
                StatusKind::Error => DANGER,
                StatusKind::Ok => SUCCESS_TEXT,
                StatusKind::Info => TEXT_SECONDARY,
            };
            ui.add(egui::Label::new(RichText::new(&self.status).font(f_prop(12.5)).color(color)).wrap());
        }

        // Футер
        ui.add_space(14.0);
        ui.separator();
        ui.add_space(6.0);
        let mut minimize = self.config.minimize_to_tray;
        if checkbox(ui, &mut minimize, "Сворачивать в трей при закрытии окна", self.tray.is_some()) {
            self.config.minimize_to_tray = minimize;
            self.save_config();
        }
        ui.add_space(4.0);
        let mut autostart = self.config.autostart;
        if checkbox(ui, &mut autostart, "Запускать сервер сразу при старте приложения", !running) {
            self.config.autostart = autostart;
            self.save_config();
        }
    }

    /// Окно «Ключ доступа» (отдельное подменю): текстовый ключ, генерация, копирование, сброс, сохранение.
    fn key_window(&mut self, ctx: &egui::Context) {
        let mut open = self.key_window_open;
        let mut want_close = false;
        let mut do_gen = false;
        let mut copy = false;
        let mut reset = false;
        let mut save = false;
        egui::Window::new("Ключ доступа")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(560.0)
            .min_width(560.0)
            .max_width(560.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "Ключ шифрования соединения между сервером и Android-клиентом. Один и тот же ключ должен быть указан здесь и в клиенте: Настройки → «Ключ доступа» (или загрузите в клиент файл доступа, который выгружает сервер).",
                    )
                    .font(f_prop(12.5))
                    .color(TEXT_SECONDARY),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Ключ — любой текст: придумайте свой или нажмите «Сгенерировать ключ» (60 символов). Можно вставить из буфера.")
                        .font(f_prop(12.5))
                        .color(TEXT_SECONDARY),
                );
                ui.add_space(8.0);
                ui.visuals_mut().extreme_bg_color = FIELD_BG;
                ui.add(
                    egui::TextEdit::multiline(&mut self.key_edit)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .font(egui::FontId::monospace(14.0))
                        .text_color(TEXT_PRIMARY),
                );
                ui.add_space(4.0);
                let len = self.key_edit.trim().chars().count();
                let is_default = self.key_edit.trim() == config::DEFAULT_INNER_KEY_HEX;
                let source = if is_default { "встроенный ключ (по умолчанию)" } else { "свой ключ" };
                ui.label(RichText::new(format!("Символов: {len}  ·  сейчас: {source}")).font(f_prop(12.0)).color(TEXT_SECONDARY));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if vk_button(ui, "Сгенерировать ключ", 190.0, 34.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, true, f_sb(13.0)).clicked() {
                        do_gen = true;
                    }
                    let can_copy = !self.key_edit.trim().is_empty();
                    if vk_button(ui, "Копировать", 120.0, 34.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, can_copy, f_sb(13.0)).clicked() {
                        copy = true;
                    }
                    if vk_button(ui, "Сбросить", 110.0, 34.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, true, f_sb(13.0)).clicked() {
                        reset = true;
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if vk_button(ui, "Сохранить и применить", 230.0, 38.0, ACCENT, ACCENT_HOVER, ACCENT_PRESSED, Color32::WHITE, true, f_sb(14.0)).clicked() {
                        save = true;
                    }
                    if vk_button(ui, "Закрыть", 110.0, 38.0, SECONDARY_BG, SECONDARY_HOVER, SECONDARY_PRESSED, LINK, true, f_sb(14.0)).clicked() {
                        want_close = true;
                    }
                });
                if !self.key_msg.is_empty() {
                    ui.add_space(8.0);
                    let color = if self.key_msg_ok { SUCCESS_TEXT } else { DANGER };
                    ui.add(egui::Label::new(RichText::new(&self.key_msg).font(f_prop(12.5)).color(color)).wrap());
                }
            });
        if do_gen {
            self.key_edit = crate::inner::generate_key_text();
            self.key_msg = "Ключ сгенерирован. Нажмите «Сохранить и применить», затем скопируйте ключ в Android-клиент.".into();
            self.key_msg_ok = true;
        }
        if copy {
            ctx.copy_text(self.key_edit.trim().to_string());
            self.key_msg = "Ключ скопирован в буфер обмена.".into();
            self.key_msg_ok = true;
        }
        if reset {
            self.key_edit = config::DEFAULT_INNER_KEY_HEX.to_string();
            self.key_msg = "В поле — встроенный ключ по умолчанию. Нажмите «Сохранить и применить».".into();
            self.key_msg_ok = true;
        }
        if save {
            let key = self.key_edit.trim().to_string();
            if key.is_empty() {
                self.key_msg = "Ключ не может быть пустым.".into();
                self.key_msg_ok = false;
            } else {
                match crate::inner::parse_psk(&key) {
                    Ok(psk) => {
                        self.config.access_key = if key == config::DEFAULT_INNER_KEY_HEX { String::new() } else { key.clone() };
                        self.save_config();
                        self.shared.set_psk(psk);
                        self.key_edit = key;
                        self.key_msg = if self.server.is_some() {
                            "Ключ сохранён в config.toml и применён сразу — в Android-клиенте укажите такой же ключ.".into()
                        } else {
                            "Ключ сохранён в config.toml — он будет использоваться при запуске сервера.".into()
                        };
                        self.key_msg_ok = true;
                    }
                    Err(e) => {
                        self.key_msg = format!("Ошибка ключа: {e}");
                        self.key_msg_ok = false;
                    }
                }
            }
        }
        if want_close {
            open = false;
        }
        self.key_window_open = open;
    }

    fn header_ui(&self, ui: &mut Ui, running: bool) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(11), VK_BLUE);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, "VK", f_bold(18.0), Color32::WHITE);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(1.0);
                ui.label(RichText::new("VK Music Local").font(f_bold(20.0)).color(TEXT_PRIMARY));
                ui.add_space(-2.0);
                ui.label(RichText::new("Локальный музыкальный сервер").font(f_prop(12.5)).color(TEXT_SECONDARY));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (text, dot, text_color) = if running {
                    ("Работает", SUCCESS, SUCCESS_TEXT)
                } else {
                    ("Остановлен", TEXT_SECONDARY, TEXT_SECONDARY)
                };
                egui::Frame::new()
                    .fill(FIELD_BG)
                    .corner_radius(CornerRadius::same(13))
                    .inner_margin(Margin::symmetric(11, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.0, dot);
                            ui.label(RichText::new(text).font(f_sb(12.5)).color(text_color));
                        });
                    });
            });
        });
    }

    fn ip_combo_ui(&mut self, ui: &mut Ui, width: f32, enabled: bool) {
        let mut changed = false;
        ui.scope(|ui| {
            ui.set_width(width);
            ui.add_enabled_ui(enabled, |ui| {
                egui::ComboBox::from_id_salt("ip_select")
                    .width(width - 12.0)
                    .selected_text(RichText::new(self.config.ip.clone()).font(f_prop(14.0)).color(TEXT_PRIMARY))
                    .show_ui(ui, |ui| {
                        ui.set_min_width(width - 20.0);
                        for ip in &self.local_ips {
                            let s = ip.to_string();
                            let label = if ip.is_loopback() { format!("{s}  (только этот компьютер)") } else { s.clone() };
                            if ui.selectable_value(&mut self.config.ip, s, RichText::new(label).font(f_prop(14.0))).changed() {
                                changed = true;
                            }
                        }
                    });
            });
        });
        if changed {
            self.save_config();
        }
    }

    /// Поле порта. `client = false` — локальный HTTP для браузера (`config.port`),
    /// `client = true` — публичный HTTPS для Android-клиента (`config.https_port`).
    fn port_field_ui(&mut self, ui: &mut Ui, width: f32, enabled: bool, client: bool) {
        let current = if client { self.config.https_port } else { self.config.port };
        let hint = if client { "8443" } else { "8080" };
        let mut text = current.to_string();
        let resp = grey_field(ui, width, enabled, |ui, w| {
            ui.add(
                egui::TextEdit::singleline(&mut text)
                    .frame(false)
                    .desired_width(w)
                    .font(f_prop(14.0))
                    .text_color(if enabled { TEXT_PRIMARY } else { TEXT_SECONDARY })
                    .hint_text(RichText::new(hint).font(f_prop(14.0)).color(TEXT_SECONDARY)),
            )
        });
        if resp.changed() {
            let digits: String = text.chars().filter(|c| c.is_ascii_digit()).take(5).collect();
            if let Ok(p) = digits.parse::<u16>() {
                let changed = if client {
                    if p != self.config.https_port {
                        self.config.https_port = p;
                        true
                    } else {
                        false
                    }
                } else if p != self.config.port {
                    self.config.port = p;
                    true
                } else {
                    false
                };
                if changed {
                    self.save_config();
                }
            }
        } else if resp.lost_focus() && text.trim().is_empty() {
            // Пустое поле при потере фокуса возвращает текущее значение.
            text = current.to_string();
        }
    }

    fn path_field_ui(&mut self, ui: &mut Ui, width: f32, enabled: bool) {
        let mut text = self.config.music_dir.clone();
        let resp = grey_field(ui, width, enabled, |ui, w| {
            ui.add(
                egui::TextEdit::singleline(&mut text)
                    .frame(false)
                    .desired_width(w)
                    .font(f_prop(14.0))
                    .text_color(if enabled { TEXT_PRIMARY } else { TEXT_SECONDARY })
                    .hint_text(RichText::new("Например, D:\\Music").font(f_prop(14.0)).color(TEXT_SECONDARY)),
            )
        });
        if resp.changed() {
            self.config.music_dir = text.trim().to_string();
        }
        if resp.lost_focus() && self.config.music_dir != self.last_scanned_dir && !self.scanning {
            self.save_config();
            self.start_scan();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.hwnd.load(Ordering::Relaxed) == 0 {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = frame.window_handle() {
                if let RawWindowHandle::Win32(w) = handle.as_raw() {
                    self.hwnd.store(w.hwnd.get(), Ordering::Relaxed);
                }
            }
        }
        // Масштаб окна под размер экрана: пересчитываем при смене монитора/разрешения.
        // Окно не изменяет размер вручную (фиксированный размер), масштабируется только содержимое.
        // monitor_size уже поделён на текущий масштаб (zoom * native), поэтому умножаем обратно
        // на zoom — иначе при смене масштаба размер «плавает» и окно бесконечно меняет размер.
        let mon = ctx.input(|i| i.viewport().monitor_size);
        let cur_zoom = ctx.zoom_factor().max(0.1);
        let logical_screen = mon.unwrap_or(egui::vec2(1600.0, 900.0)) * cur_zoom;
        let base_scale = wanted_scale(logical_screen);
        let mut zoom_changed = false;
        if (base_scale - self.applied_scale).abs() > 0.03 {
            zoom_changed = true;
            self.applied_scale = base_scale;
            ctx.set_zoom_factor(base_scale);
            // Новый масштаб применяется в конце кадра, а InnerSize умножается на текущий
            // (старый) pixels_per_point — поэтому запрашиваем размер с поправкой base / cur_zoom.
            // В итоге логический размер окна всегда 600×700, а физический — 600×700 × масштаб.
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(WIN_W, WIN_H) * (base_scale / cur_zoom)));
            ctx.request_repaint();
        }

        self.poll_events(ctx);

        if ctx.input(|i| i.viewport().close_requested()) && !self.force_exit {
            // Сворачиваем в трей, только если он включён и иконка реально есть в оболочке;
            // иначе «спрятанное» окно без иконки стало бы недоступным процессом.
            if self.config.minimize_to_tray && self.tray_icon_present() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.hide_to_tray(ctx);
            } else {
                self.request_quit(ctx);
            }
        }

        self.draw(ctx, zoom_changed);
        if self.key_window_open {
            self.key_window(ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(150));
    }
}

// ---------- Вспомогательные виджеты ----------

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(f_prop(12.0)).color(TEXT_SECONDARY));
    ui.add_space(1.0);
}

/// Серое скруглённое поле ввода; возвращает Response внутреннего TextEdit.
fn grey_field(ui: &mut Ui, width: f32, enabled: bool, add: impl FnOnce(&mut Ui, f32) -> Response) -> Response {
    let inner_w = (width - 24.0).max(20.0);
    let bg = if enabled { FIELD_BG } else { Color32::from_rgb(0xF7, 0xF8, 0xF9) };
    let mut resp = egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            add(ui, inner_w)
        })
        .inner;
    if !enabled {
        // Неактивное поле: приглушаем текст/иконку и перехватываем клики, чтобы его нельзя было менять.
        ui.painter().rect_filled(resp.rect.expand(1.0), CornerRadius::same(10), Color32::from_rgba_unmultiplied(0xF7, 0xF8, 0xF9, 135));
        resp = ui.interact(resp.rect, ui.id().with(("disabled_field", resp.id)), Sense::hover());
    }
    resp
}

fn vk_button(
    ui: &mut Ui,
    text: &str,
    width: f32,
    height: f32,
    fill: Color32,
    hover: Color32,
    pressed: Color32,
    text_color: Color32,
    enabled: bool,
    font: FontId,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let (bg, fg) = if !enabled {
        (DISABLED_BG, DISABLED_TEXT)
    } else if resp.is_pointer_button_down_on() {
        (pressed, text_color)
    } else if resp.hovered() {
        (hover, text_color)
    } else {
        (fill, text_color)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

fn checkbox(ui: &mut Ui, value: &mut bool, text: &str, enabled: bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(18.0), if enabled { Sense::click() } else { Sense::hover() });
        let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
        if resp.clicked() {
            *value = !*value;
            changed = true;
        }
        if *value {
            ui.painter().rect_filled(rect, CornerRadius::same(5), if enabled { ACCENT } else { DISABLED_TEXT });
            let c = rect.center();
            let stroke = Stroke::new(2.0_f32, Color32::WHITE);
            ui.painter().line_segment([c + Vec2::new(-4.5, 0.0), c + Vec2::new(-1.2, 3.3)], stroke);
            ui.painter().line_segment([c + Vec2::new(-1.2, 3.3), c + Vec2::new(4.8, -3.3)], stroke);
        } else {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(5),
                Stroke::new(1.5_f32, Color32::from_rgb(0xA5, 0xAE, 0xB8)),
                egui::StrokeKind::Inside,
            );
        }
        let color = if enabled { TEXT_PRIMARY } else { DISABLED_TEXT };
        if ui.add(egui::Label::new(RichText::new(text).font(f_prop(13.0)).color(color)).sense(if enabled { Sense::click() } else { Sense::hover() })).clicked() && enabled {
            *value = !*value;
            changed = true;
        }
    });
    changed
}

fn create_tray(toggle_text: &str, tooltip: &str) -> (Option<TrayIcon>, Option<MenuItem>) {
    let menu = Menu::new();
    let open = MenuItem::with_id("open", "Открыть окно", true, None);
    let toggle = MenuItem::with_id("toggle", toggle_text, true, None);
    let quit = MenuItem::with_id("quit", "Выход", true, None);
    let sep1 = PredefinedMenuItem::separator();
    let sep2 = PredefinedMenuItem::separator();
    if menu.append_items(&[&open, &sep1, &toggle, &sep2, &quit]).is_err() {
        return (None, None);
    }
    let Some(icon) = icons::make_tray_icon() else {
        return (None, None);
    };
    match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        // Левый клик — открыть окно, правый — меню (как у классических приложений Windows).
        .with_menu_on_left_click(false)
        .with_tooltip(tooltip)
        .with_icon(icon)
        .build()
    {
        Ok(tray) => (Some(tray), Some(toggle)),
        Err(_) => (None, None),
    }
}

/// Русская форма множественного числа: 1 трек, 2 трека, 5 треков.
fn plural(n: u64, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let n100 = n % 100;
    let n10 = n % 10;
    if n100 >= 11 && n100 <= 14 {
        many
    } else if n10 == 1 {
        one
    } else if (2..=4).contains(&n10) {
        few
    } else {
        many
    }
}

/// Слушатели трея: работают в фоновом потоке, чтобы клики по меню и иконке
/// обрабатывались даже когда окно скрыто и поток GUI спит. Каждое событие
/// будит egui через `request_repaint`, а команда передаётся в GUI через канал.
fn start_tray_listeners(tx: Sender<TrayCmd>, ctx: egui::Context, hwnd: Arc<AtomicIsize>) {
    let menu_tx = tx.clone();
    let menu_ctx = ctx.clone();
    let menu_hwnd = hwnd.clone();
    std::thread::Builder::new()
        .name("tray-menu".into())
        .spawn(move || {
            while let Ok(event) = MenuEvent::receiver().recv() {
                let cmd = match event.id.0.as_str() {
                    "open" => TrayCmd::Show,
                    "toggle" => TrayCmd::Toggle,
                    "quit" => TrayCmd::Quit,
                    _ => continue,
                };
                if menu_tx.send(cmd).is_err() {
                    break;
                }
                wake_window(menu_hwnd.load(Ordering::Relaxed));
                menu_ctx.request_repaint();
            }
        })
        .ok();

    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        // Левый клик (и двойной клик) показывает окно; контекстное меню — по правому клику.
        let activate = match event {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => true,
            TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => true,
            _ => false,
        };
        if activate {
            let _ = tx.send(TrayCmd::Show);
            wake_window(hwnd.load(Ordering::Relaxed));
            ctx.request_repaint();
        }
    }));
}

/// Фоновый сторож иконки трея: работает отдельным потоком, потому что когда окно
/// скрыто в трей, `App::update` не вызывается. Каждые 2 секунды проверяет, находит ли
/// оболочка иконку (`Shell_NotifyIconGetRect`); если иконка пропала (например, её
/// «съело» сворачивание окна или сбой оболочки) — просит GUI пересоздать её.
fn start_tray_watchdog(
    tx: Sender<TrayCmd>,
    ctx: egui::Context,
    main_hwnd: Arc<AtomicIsize>,
    tray_hwnd: Arc<AtomicIsize>,
    running: Arc<AtomicBool>,
) {
    #[cfg(windows)]
    {
        std::thread::Builder::new()
            .name("tray-watchdog".into())
            // Фоновый поток: при выходе из приложения просто завершается вместе с процессом.
            .spawn(move || {
                let mut ever_seen = false;
                let mut misses = 0u8;
                while running.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(2000));
                    if !running.load(Ordering::Relaxed) {
                        break;
                    }
                    let h = tray_hwnd.load(Ordering::Relaxed);
                    if h == 0 {
                        ever_seen = false;
                        misses = 0;
                        continue;
                    }
                    if tray_win::is_present(h as *mut core::ffi::c_void) {
                        ever_seen = true;
                        misses = 0;
                        continue;
                    }
                    if !ever_seen {
                        continue;
                    }
                    misses = misses.saturating_add(1);
                    if misses < 2 {
                        continue;
                    }
                    misses = 0;
                    if tx.send(TrayCmd::RecreateTray).is_err() {
                        break;
                    }
                    wake_window(main_hwnd.load(Ordering::Relaxed));
                    ctx.request_repaint();
                }
            })
            .ok();
    }
    #[cfg(not(windows))]
    {
        let _ = (tx, ctx, main_hwnd, tray_hwnd, running);
    }
}

/// Win32-вызовы для трея: поиск uID иконки, проверка её наличия и всплывающая подсказка.
#[cfg(windows)]
mod tray_win {
    use core::ffi::c_void;

    const NIM_MODIFY: u32 = 0x0000_0001;
    const NIF_INFO: u32 = 0x0000_0010;
    const NIIF_INFO: u32 = 0x0000_0001;
    const NIIF_RESPECT_QUIET_TIME: u32 = 0x0000_0080;

    #[repr(C)]
    struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }
    #[repr(C)]
    struct NotifyIconIdentifier {
        cb_size: u32,
        hwnd: *mut c_void,
        u_id: u32,
        guid_item: Guid,
    }
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct NotifyIconDataW {
        cb_size: u32,
        hwnd: *mut c_void,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: *mut c_void,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_version: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: Guid,
        h_balloon_icon: *mut c_void,
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconGetRect(id: *const NotifyIconIdentifier, rect: *mut Rect) -> i32;
        fn Shell_NotifyIconW(msg: u32, data: *const NotifyIconDataW) -> i32;
    }

    /// Ищет uID, под которым иконка зарегистрирована для окна `hwnd` (tray-icon не отдаёт его наружу).
    fn find_uid(hwnd: *mut c_void) -> Option<u32> {
        for id in 1u32..=64 {
            let ident = NotifyIconIdentifier {
                cb_size: std::mem::size_of::<NotifyIconIdentifier>() as u32,
                hwnd,
                u_id: id,
                guid_item: Guid { d1: 0, d2: 0, d3: 0, d4: [0; 8] },
            };
            let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            if unsafe { Shell_NotifyIconGetRect(&ident, &mut r) } == 0 {
                return Some(id);
            }
        }
        None
    }

    /// Находит ли оболочка иконку трея этого окна.
    pub fn is_present(hwnd: *mut c_void) -> bool {
        !hwnd.is_null() && find_uid(hwnd).is_some()
    }

    /// Всплывающее уведомление трея «приложение свёрнуто в трей» (`NIM_MODIFY` + `NIF_INFO`).
    pub fn show_balloon(hwnd: *mut c_void) {
        let Some(uid) = find_uid(hwnd) else {
            return;
        };
        let mut nid: NotifyIconDataW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = uid;
        nid.u_flags = NIF_INFO;
        nid.dw_info_flags = NIIF_INFO | NIIF_RESPECT_QUIET_TIME;
        let put = |dst: &mut [u16], s: &str| {
            for (i, ch) in s.encode_utf16().take(dst.len() - 1).enumerate() {
                dst[i] = ch;
            }
        };
        put(&mut nid.sz_info_title, "VK Music Local");
        put(
            &mut nid.sz_info,
            "Приложение свёрнуто в трей и продолжает работать. Значок — в области уведомлений (стрелка ∧ рядом с часами).",
        );
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
}

/// Будит скрытое в трей окно: egui/eframe перерисовывает окно только по `WM_PAINT`,
/// а скрытое окно не получает `WM_PAINT` от `RedrawWindow`. Поэтому после команды из
/// трея отправляем сообщение напрямую, чтобы `App::update` выполнился и обработал команду.
fn wake_window(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn PostMessageW(hwnd: *mut core::ffi::c_void, msg: u32, wparam: usize, lparam: isize) -> i32;
        }
        const WM_PAINT: u32 = 0x000F;
        unsafe {
            PostMessageW(hwnd as *mut core::ffi::c_void, WM_PAINT, 0, 0);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let win_fonts = Path::new("C:\\Windows\\Fonts");
    let mut reg: Vec<String> = Vec::new();
    let mut bold: Vec<String> = Vec::new();
    let mut semi: Vec<String> = Vec::new();
    for (file, name, bucket) in [("segoeui.ttf", "vk_reg", 0u8), ("seguisb.ttf", "vk_sb", 1u8), ("segoeuib.ttf", "vk_bold", 2u8)] {
        if let Ok(bytes) = std::fs::read(win_fonts.join(file)) {
            fonts.font_data.insert(name.to_string(), Arc::new(egui::FontData::from_owned(bytes)));
            match bucket {
                0 => reg.push(name.to_string()),
                1 => semi.push(name.to_string()),
                _ => bold.push(name.to_string()),
            }
        }
    }
    if !reg.is_empty() {
        let default_prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();

        let mut prop = reg.clone();
        prop.extend(default_prop.clone());
        fonts.families.insert(FontFamily::Proportional, prop.clone());

        let mut bold_family = bold.clone();
        if bold_family.is_empty() {
            bold_family = semi.clone();
        }
        bold_family.extend(reg.clone());
        bold_family.extend(default_prop.clone());
        fonts.families.insert(fam_bold(), bold_family);

        let mut semi_family = semi.clone();
        semi_family.extend(bold.clone());
        semi_family.extend(reg.clone());
        semi_family.extend(default_prop);
        fonts.families.insert(fam_semibold(), semi_family);
    }
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = PAGE_BG;
    v.window_fill = CARD_BG;
    v.override_text_color = Some(TEXT_PRIMARY);
    v.extreme_bg_color = FIELD_BG;
    v.faint_bg_color = FIELD_BG;
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = LINK;

    let round = CornerRadius::same(9);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = round;
        w.bg_stroke = Stroke::NONE;
    }
    v.widgets.inactive.weak_bg_fill = FIELD_BG;
    v.widgets.inactive.bg_fill = FIELD_BG;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xE9, 0xEC, 0xF0);
    v.widgets.hovered.bg_fill = Color32::from_rgb(0xE9, 0xEC, 0xF0);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0xDF, 0xE4, 0xEA);
    v.widgets.active.bg_fill = Color32::from_rgb(0xDF, 0xE4, 0xEA);
    v.widgets.open.weak_bg_fill = Color32::from_rgb(0xE9, 0xEC, 0xF0);
    v.widgets.open.bg_fill = Color32::from_rgb(0xE9, 0xEC, 0xF0);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0xE3, 0xE6, 0xEA));
    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.window_margin = Margin::same(8);
    style.spacing.menu_margin = Margin::same(6);
    // Текст по умолчанию — Segoe UI.
    for (_, id) in style.text_styles.iter_mut() {
        id.family = FontFamily::Proportional;
    }
    ctx.set_style(style);
}
