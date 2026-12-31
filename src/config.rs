//! Конфигурация и пути приложения.
//!
//! Рядом с exe создаются только `config.toml` и папка `альбомы/`.
//! Кеш индекса библиотеки живёт в `%LOCALAPPDATA%\VKMusicLocal`.

use std::fs;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

/// Альбом в `config.toml` (блок `[[albums]]`). Один файл настроек хранит и параметры сервера, и альбомы.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct AlbumConfig {
    /// Название альбома.
    pub name: String,
    /// Треки: путь относительно папки с музыкой (как в `rel_path`) или строка «Исполнитель - Название».
    #[serde(default)]
    pub tracks: Vec<String>,
    /// Необязательная обложка в виде data URI (`data:image/png;base64,...`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
}

/// Общий мьютекс на чтение/запись `config.toml` из окна лаунчера и сервера.
fn config_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn read_raw(path: &Path) -> Option<Config> {
    fs::read_to_string(path).ok().and_then(|s| toml::from_str(&s).ok())
}

fn write_raw(path: &Path, cfg: &Config) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let text = toml::to_string_pretty(cfg).unwrap_or_default();
    fs::write(path, text)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    /// IP, на котором слушает публичный TLS-листенер для Android-клиента. Пусто — выбрать первый LAN-адрес.
    pub ip: String,
    /// Порт локального HTTP-сервера (только 127.0.0.1) для браузера на этом ПК.
    pub port: u16,
    /// Порт публичного HTTPS/mTLS-листенера (для Android-клиента).
    pub https_port: u16,
    /// Папка с музыкой (рекурсивно).
    pub music_dir: String,
    /// Открывать браузер сразу после запуска сервера.
    pub open_browser: bool,
    /// При закрытии окна сворачиваться в трей, а не выходить.
    pub minimize_to_tray: bool,
    /// Запускать сервер сразу при старте приложения (без нажатия кнопки).
    pub autostart: bool,
    /// Текстовый ключ доступа для Android-клиента (тот же, что вводится в настройках клиента).
    /// Пусто — используется встроенный ключ по умолчанию (`DEFAULT_INNER_KEY_HEX`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub access_key: String,
    /// Альбомы пользователя (`[[albums]]` в этом же файле). Должно оставаться последним полем:
    /// TOML-сериализатор выводит массивы таблиц после обычных ключей.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub albums: Vec<AlbumConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ip: String::new(),
            port: 8080,
            https_port: 8443,
            music_dir: String::new(),
            open_browser: true,
            minimize_to_tray: true,
            autostart: false,
            access_key: String::new(),
            albums: Vec::new(),
        }
    }
}

impl Config {
    /// Сохраняет настройки, не теряя альбомы, которые сервер мог записать в тот же файл.
    /// Перед записью файл перечитывается под общим мьютексом.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let _guard = config_lock().lock().unwrap_or_else(|e| e.into_inner());
        let mut cfg = self.clone();
        if let Some(existing) = read_raw(path) {
            cfg.albums = existing.albums;
        }
        write_raw(path, &cfg)
    }

    pub fn load_or_init(path: &Path) -> Self {
        let mut cfg: Config = read_raw(path).unwrap_or_default();
        if cfg.port == 0 {
            cfg.port = 8080;
        }
        if cfg.https_port == 0 {
            cfg.https_port = 8443;
        }
        if cfg.https_port == cfg.port {
            cfg.https_port = if cfg.port == 8443 { 8444 } else { 8443 };
        }
        if cfg.ip.trim().is_empty() {
            cfg.ip = default_ip().to_string();
        }
        // Сохраняем, чтобы у пользователя появился редактируемый файл.
        let _ = cfg.save(path);
        cfg
    }
}

/// Альбомы из `config.toml` (пусто, если файла/блока нет).
pub fn load_albums(path: &Path) -> Vec<AlbumConfig> {
    let _guard = config_lock().lock().unwrap_or_else(|e| e.into_inner());
    read_raw(path).map(|c| c.albums).unwrap_or_default()
}

/// Записывает альбомы в `config.toml`, сохраняя остальные настройки из файла.
pub fn save_albums(path: &Path, albums: Vec<AlbumConfig>) -> Result<(), String> {
    let _guard = config_lock().lock().unwrap_or_else(|e| e.into_inner());
    let mut cfg = read_raw(path).unwrap_or_default();
    cfg.albums = albums;
    write_raw(path, &cfg).map_err(|e| format!("Не удалось сохранить config.toml: {e}"))
}

/// Все локальные IPv4-адреса машины (сначала LAN, потом loopback).
pub fn local_ipv4s() -> Vec<Ipv4Addr> {
    let mut lan: Vec<Ipv4Addr> = Vec::new();
    if let Ok(ifaces) = if_addrs::get_if_addrs() {
        for iface in ifaces {
            if let if_addrs::IfAddr::V4(v4) = iface.addr {
                let ip = v4.ip;
                if !ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified() && !ip.is_multicast() {
                    lan.push(ip);
                }
            }
        }
    }
    lan.sort();
    lan.dedup();
    lan.push(Ipv4Addr::LOCALHOST);
    lan
}

/// Первый LAN-адрес, иначе 127.0.0.1.
pub fn default_ip() -> Ipv4Addr {
    local_ipv4s().into_iter().next().unwrap_or(Ipv4Addr::LOCALHOST)
}

pub fn is_local_ip(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || local_ipv4s().contains(&ip)
}

/// Папка, где лежат exe, config.toml и альбомы. Если рядом с exe писать нельзя —
/// используем `%LOCALAPPDATA%\VKMusicLocal`.
pub fn app_dir() -> PathBuf {
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())) {
        if is_writable(&dir) {
            return dir;
        }
    }
    data_dir()
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(".vkmusic_write_test");
    match fs::OpenOptions::new().write(true).create(true).truncate(true).open(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// `%LOCALAPPDATA%\VKMusicLocal` (или папка exe, если переменной нет).
pub fn data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("VKMusicLocal");
        }
    }
    app_dir()
}

pub fn config_path(app_dir: &Path) -> PathBuf {
    app_dir.join("config.toml")
}

pub fn cache_path(app_dir: &Path) -> PathBuf {
    let _ = app_dir;
    data_dir().join("index.json")
}

/// Действующий текстовый ключ доступа: из `config.toml`, иначе встроенный.
pub fn effective_access_key(cfg: &Config) -> String {
    let k = cfg.access_key.trim();
    if k.is_empty() { DEFAULT_INNER_KEY_HEX.to_string() } else { k.to_string() }
}

/// Ключ внутреннего шифрованного слоя (Кузнечик), встроенный по умолчанию.
pub const DEFAULT_INNER_KEY_HEX: &str = "5bu8mnYpStx2m5Sx63PQSKIqFKIDYIRfRc4AvW21M8YNFoAuNV0oMQsspJWP";

pub fn inner_key_path() -> PathBuf {
    data_dir().join("inner.key")
}

pub fn tls_dir() -> PathBuf {
    data_dir().join("tls")
}

/// Читает ключ из `%LOCALAPPDATA%\VKMusicLocal\inner.key`; если файла нет — создаёт его
/// со встроенным ключом. Чтобы сменить ключ, достаточно заменить текст в файле (и загрузить
/// такой же ключ в настройках Android-клиента).
/// Ключ внутреннего слоя всегда берётся из встроенной константы (паритет с Android-клиентом).
pub fn load_or_init_inner_key() -> [u8; 32] {
    crate::inner::parse_psk(DEFAULT_INNER_KEY_HEX).expect("встроенный ключ корректен")
}

#[allow(dead_code)]
pub fn read_inner_key() -> [u8; 32] {
    load_or_init_inner_key()
}
