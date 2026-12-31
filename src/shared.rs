//! Общее состояние библиотеки: используется и десктоп-лаунчером, и HTTP-сервером.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use serde::Serialize;

use crate::albums::{self, Album};
use crate::config;
use crate::library::{self, CoverBytes, Track};
use crate::util::now_unix;

pub struct Paths {
    #[allow(dead_code)]
    pub app_dir: PathBuf,
    /// Единый файл настроек: в нём же хранятся альбомы (`[[albums]]`).
    pub config_path: PathBuf,
    pub cache_path: PathBuf,
}

pub struct Data {
    pub music_dir: PathBuf,
    pub tracks: Vec<Track>,
    pub by_id: HashMap<String, usize>,
    pub albums: Vec<Album>,
    pub scanned_at: u64,
    pub scan_duration_ms: u64,
    pub errors: Vec<String>,
}

pub struct Shared {
    pub paths: Paths,
    data: RwLock<Data>,
    cover_cache: Mutex<HashMap<String, Option<Arc<CoverBytes>>>>,
    album_lock: Mutex<()>,
    /// Ключ доступа (PSK «Кузнечика») публичного листенера; меняется из окна сервера без перезапуска.
    psk: RwLock<crate::inner::Psk>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ScanSummary {
    pub tracks: usize,
    pub albums: usize,
    pub errors: usize,
    pub duration_ms: u64,
    pub scanned_at: u64,
    pub music_dir: String,
    pub first_error: Option<String>,
}

#[derive(Serialize)]
pub struct LibraryDto {
    pub music_dir: String,
    pub scanned_at: u64,
    pub scan_duration_ms: u64,
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
    pub errors: Vec<String>,
}

impl Shared {
    pub fn new(app_dir: &Path) -> Self {
        let config_path = config::config_path(app_dir);
        // Однократно переносим старые HTML-альбомы из папки «альбомы» в config.toml.
        albums::migrate_legacy_albums(app_dir, &config_path);
        let music_dir = PathBuf::new();
        let cfg = config::Config::load_or_init(&config_path);
        let psk = crate::inner::parse_psk(&config::effective_access_key(&cfg)).expect("ключ доступа корректен");
        Shared {
            paths: Paths {
                app_dir: app_dir.to_path_buf(),
                config_path,
                cache_path: config::cache_path(app_dir),
            },
            data: RwLock::new(Data {
                music_dir,
                tracks: Vec::new(),
                by_id: HashMap::new(),
                albums: Vec::new(),
                scanned_at: 0,
                scan_duration_ms: 0,
                errors: Vec::new(),
            }),
            cover_cache: Mutex::new(HashMap::new()),
            album_lock: Mutex::new(()),
            psk: RwLock::new(psk),
        }
    }

    /// Текущий ключ доступа (PSK) публичного TLS-листенера.
    pub fn psk(&self) -> crate::inner::Psk {
        *self.psk.read().unwrap_or_else(|e| e.into_inner())
    }

    /// Заменить ключ доступа без перезапуска сервера (новые подключения используют его сразу).
    pub fn set_psk(&self, psk: crate::inner::Psk) {
        *self.psk.write().unwrap_or_else(|e| e.into_inner()) = psk;
    }

    /// Если папка сменилась — сразу очищаем старую библиотеку, чтобы сервер
    /// не отдавал треки из прошлой папки, пока идёт сканирование.
    pub fn prepare_dir(&self, dir: &Path) {
        let same = { self.data.read().unwrap().music_dir == dir };
        if same {
            return;
        }
        let cfgs = config::load_albums(&self.paths.config_path);
        let mut albums = albums::load_albums_from_config(&cfgs);
        albums::resolve_albums(&mut albums, &[]);
        {
            let mut data = self.data.write().unwrap();
            if data.music_dir != dir {
                data.music_dir = dir.to_path_buf();
                data.tracks.clear();
                data.by_id.clear();
                data.albums = albums;
                data.scanned_at = 0;
                data.scan_duration_ms = 0;
                data.errors.clear();
            }
        }
        self.cover_cache.lock().unwrap().clear();
    }

    /// Версия библиотеки (для опроса изменений со страницы).
    pub fn version_info(&self) -> (u64, u64) {
        let data = self.data.read().unwrap();
        (data.scanned_at, data.scan_duration_ms)
    }

    /// Короткая статистика для окна лаунчера.
    pub fn stats(&self) -> (usize, usize) {
        let data = self.data.read().unwrap();
        (data.tracks.len(), data.albums.len())
    }

    /// Полное сканирование папки с музыкой и альбомов. Блокирующая функция.
    pub fn rescan(&self, music_dir: &Path) -> ScanSummary {
        let started = Instant::now();
        let (tracks, errors) = library::scan_tracks(music_dir, &self.paths.cache_path);
        let cfgs = config::load_albums(&self.paths.config_path);
        let mut albums = albums::load_albums_from_config(&cfgs);
        albums::resolve_albums(&mut albums, &tracks);
        let by_id = tracks.iter().enumerate().map(|(i, t)| (t.id.clone(), i)).collect();
        let duration_ms = started.elapsed().as_millis() as u64;
        let scanned_at = now_unix();
        let summary = ScanSummary {
            tracks: tracks.len(),
            albums: albums.len(),
            errors: errors.len(),
            duration_ms,
            scanned_at,
            music_dir: music_dir.to_string_lossy().to_string(),
            first_error: errors.first().cloned(),
        };
        {
            let mut data = self.data.write().unwrap();
            data.music_dir = music_dir.to_path_buf();
            data.tracks = tracks;
            data.by_id = by_id;
            data.albums = albums;
            data.scanned_at = scanned_at;
            data.scan_duration_ms = duration_ms;
            data.errors = errors;
        }
        self.cover_cache.lock().unwrap().clear();
        summary
    }

    /// Перечитывает только альбомы (после создания/изменения/удаления).
    pub fn reload_albums(&self) {
        let tracks: Vec<Track> = { self.data.read().unwrap().tracks.clone() };
        let cfgs = config::load_albums(&self.paths.config_path);
        let mut albums = albums::load_albums_from_config(&cfgs);
        albums::resolve_albums(&mut albums, &tracks);
        self.data.write().unwrap().albums = albums;
    }

    pub fn library(&self) -> LibraryDto {
        let data = self.data.read().unwrap();
        LibraryDto {
            music_dir: data.music_dir.to_string_lossy().to_string(),
            scanned_at: data.scanned_at,
            scan_duration_ms: data.scan_duration_ms,
            tracks: data.tracks.clone(),
            albums: data.albums.clone(),
            errors: data.errors.clone(),
        }
    }

    pub fn track(&self, id: &str) -> Option<Track> {
        let data = self.data.read().unwrap();
        data.by_id.get(id).and_then(|&i| data.tracks.get(i)).cloned()
    }

    pub fn music_dir(&self) -> PathBuf {
        self.data.read().unwrap().music_dir.clone()
    }

    /// Полный путь к аудиофайлу трека (или `None`, если трек не найден).
    pub fn track_path(&self, id: &str) -> Option<PathBuf> {
        let music_dir = self.music_dir();
        let track = self.track(id)?;
        Some(music_dir.join(track.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR)))
    }

    /// Меняет название, исполнителя (и, если передан, альбом) в тегах файла,
    /// затем пересканирует библиотеку и возвращает обновлённый трек.
    pub fn update_track_tags(&self, id: &str, title: &str, artist: &str, album: Option<&str>) -> Result<Track, String> {
        let music_dir = self.music_dir();
        let path = self.track_path(id).ok_or_else(|| "Трек не найден".to_string())?;
        if !path.is_file() {
            return Err(format!("Файл не найден: {}", path.display()));
        }
        library::write_tags(&path, title, artist, album)?;
        self.rescan(&music_dir);
        self.track(id).ok_or_else(|| "Трек не найден после обновления тегов".to_string())
    }

    /// Обложка трека (лениво читается из файла и кешируется в памяти).
    pub fn cover(&self, id: &str) -> Option<Arc<CoverBytes>> {
        if let Some(cached) = self.cover_cache.lock().unwrap().get(id) {
            return cached.clone();
        }
        let Some(track) = self.track(id) else {
            return None;
        };
        let music_dir = self.music_dir();
        let loaded = library::load_cover(&track, &music_dir).map(Arc::new);
        self.cover_cache.lock().unwrap().insert(id.to_string(), loaded.clone());
        loaded
    }

    /// Обложка альбома (data URI из `config.toml`).
    pub fn album_cover(&self, album_id: &str) -> Option<CoverBytes> {
        let data = self.data.read().unwrap();
        data.albums.iter().find(|a| a.id == album_id).and_then(|a| a.cover.clone())
    }

    /// Создаёт альбом из отмеченных треков в `config.toml` (`[[albums]]`). Возвращает id нового альбома.
    pub fn create_album(&self, name: &str, track_ids: &[String]) -> Result<String, String> {
        let tracks: Vec<Track> = {
            let data = self.data.read().unwrap();
            let mut seen = std::collections::HashSet::new();
            track_ids
                .iter()
                .filter(|id| seen.insert((*id).clone()))
                .filter_map(|id| data.by_id.get(id).and_then(|&i| data.tracks.get(i)).cloned())
                .collect()
        };
        let refs: Vec<&Track> = tracks.iter().collect();
        let _guard = self.album_lock.lock().unwrap();
        let mut cfgs = config::load_albums(&self.paths.config_path);
        let id = albums::create_album(&mut cfgs, name, &refs)?;
        config::save_albums(&self.paths.config_path, cfgs)?;
        drop(_guard);
        self.reload_albums();
        Ok(id)
    }

    /// Добавляет треки в альбом. Возвращает количество добавленных.
    pub fn append_album(&self, album_id: &str, track_ids: &[String]) -> Result<usize, String> {
        let (new_tracks, all_tracks): (Vec<Track>, Vec<Track>) = {
            let data = self.data.read().unwrap();
            let mut seen = std::collections::HashSet::new();
            let new_tracks = track_ids
                .iter()
                .filter(|id| seen.insert((*id).clone()))
                .filter_map(|id| data.by_id.get(id).and_then(|&i| data.tracks.get(i)).cloned())
                .collect();
            (new_tracks, data.tracks.clone())
        };
        if new_tracks.is_empty() {
            return Ok(0);
        }
        let refs: Vec<&Track> = new_tracks.iter().collect();
        let _guard = self.album_lock.lock().unwrap();
        let mut cfgs = config::load_albums(&self.paths.config_path);
        let added = albums::append_tracks(&mut cfgs, album_id, &refs, &all_tracks)?;
        if added > 0 {
            config::save_albums(&self.paths.config_path, cfgs)?;
        }
        drop(_guard);
        self.reload_albums();
        Ok(added)
    }

    /// Убирает треки из альбома (трек остаётся в библиотеке и в других альбомах).
    pub fn remove_from_album(&self, album_id: &str, track_ids: &[String]) -> Result<usize, String> {
        let ids: std::collections::HashSet<String> = track_ids.iter().cloned().collect();
        if ids.is_empty() {
            return Ok(0);
        }
        let all_tracks: Vec<Track> = self.data.read().unwrap().tracks.clone();
        let _guard = self.album_lock.lock().unwrap();
        let mut cfgs = config::load_albums(&self.paths.config_path);
        let removed = albums::remove_tracks(&mut cfgs, album_id, &ids, &all_tracks)?;
        if removed > 0 {
            config::save_albums(&self.paths.config_path, cfgs)?;
        }
        drop(_guard);
        self.reload_albums();
        Ok(removed)
    }

    pub fn delete_album(&self, album_id: &str) -> Result<(), String> {
        let _guard = self.album_lock.lock().unwrap();
        let mut cfgs = config::load_albums(&self.paths.config_path);
        albums::delete_album(&mut cfgs, album_id)?;
        config::save_albums(&self.paths.config_path, cfgs)?;
        drop(_guard);
        self.reload_albums();
        Ok(())
    }
}
