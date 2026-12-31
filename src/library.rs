//! Сканирование музыкальной папки, чтение тегов (lofty), обложки, кеш индекса.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use lofty::prelude::*;
use serde::{Deserialize, Serialize};

use crate::util::{audio_mime_for_path, hash_id, image_mime_for_bytes};

/// Поддерживаемые расширения аудиофайлов (нижний регистр).
pub const AUDIO_EXTS: &[&str] = &[
    "mp3", "flac", "m4a", "mp4", "ogg", "oga", "opus", "wav", "aac", "wma", "ape", "aiff", "aif", "mpc", "wv",
];

const FOLDER_COVER_PRIORITY: &[&str] = &[
    "cover.jpg", "cover.jpeg", "cover.png", "cover.webp", "cover.gif", "cover.bmp", "folder.jpg", "folder.jpeg",
    "folder.png", "folder.webp", "front.jpg", "front.jpeg", "front.png", "front.webp", "album.jpg", "album.jpeg",
    "album.png", "album.webp", "artwork.jpg", "artwork.jpeg", "artwork.png", "artwork.webp",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum CoverKind {
    None,
    Embedded,
    Folder { file: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
    /// Путь относительно music_dir, всегда с прямыми слэшами.
    pub rel_path: String,
    /// Папка трека относительно music_dir ("" для корня).
    pub folder: String,
    #[serde(rename = "cover")]
    pub cover: CoverKind,
    pub mtime: u64,
    pub size: u64,
    pub track_no: Option<u32>,
}

impl Track {
    #[allow(dead_code)]
    pub fn display_artist(&self) -> &str {
        if self.artist.trim().is_empty() { "Неизвестный исполнитель" } else { self.artist.trim() }
    }
}

#[derive(Clone, Debug)]
pub struct CoverBytes {
    pub data: Vec<u8>,
    pub mime: String,
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    mtime: u64,
    size: u64,
    track: Track,
}

/// Версия формата кеша: при изменении логики разбора тегов старые кеши сбрасываются.
const CACHE_VERSION: u32 = 2;

#[derive(Serialize, Deserialize)]
struct IndexCache {
    #[serde(default)]
    version: u32,
    music_dir: String,
    entries: HashMap<String, CacheEntry>,
}

impl IndexCache {
    fn empty() -> Self {
        Self { version: CACHE_VERSION, music_dir: String::new(), entries: HashMap::new() }
    }
}

struct Candidate {
    full_path: PathBuf,
    rel_path: String,
    folder: String,
    mtime: u64,
    size: u64,
    folder_cover: Option<String>,
}

fn is_hidden_entry(entry: &walkdir::DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    if name.starts_with('.') {
        return true;
    }
    let lower = name.to_lowercase();
    lower == "$recycle.bin" || lower == "system volume information"
}

fn file_mtime_size(path: &Path) -> (u64, u64) {
    match fs::metadata(path) {
        Ok(meta) => {
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            (mtime, meta.len())
        }
        Err(_) => (0, 0),
    }
}

/// Ищет обложку в папке с музыкой (cover.jpg, folder.jpg, front.png, ...).
pub fn find_folder_cover(dir: &Path) -> Option<String> {
    let entries = fs::read_dir(dir).ok()?;
    let mut names: Vec<String> = Vec::new();
    for e in entries.flatten() {
        if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
            names.push(e.file_name().to_string_lossy().to_string());
        }
    }
    for want in FOLDER_COVER_PRIORITY {
        if let Some(found) = names.iter().find(|n| n.to_lowercase() == *want) {
            return Some(found.clone());
        }
    }
    None
}

fn strip_track_prefix(s: &str) -> String {
    let trimmed = s.trim();
    let bytes = trimmed.as_bytes();
    let mut digits = 0;
    while digits < bytes.len() && bytes[digits].is_ascii_digit() && digits < 4 {
        digits += 1;
    }
    if digits > 0 && digits < bytes.len() {
        let rest = &trimmed[digits..];
        for sep in [". ", ") ", "- ", "] "] {
            if let Some(r) = rest.strip_prefix(sep) {
                let r = r.trim();
                if !r.is_empty() {
                    return r.to_string();
                }
            }
        }
    }
    trimmed.to_string()
}

/// Разбор имени файла: «Исполнитель - Название» или просто «Название».
fn parse_from_filename(stem: &str) -> (String, String) {
    let stem = stem.trim();
    for sep in [" - ", " – ", " — ", " − ", " ― ", " ‒ "] {
        if let Some(pos) = stem.find(sep) {
            let left = stem[..pos].trim();
            let right = stem[pos + sep.len()..].trim();
            if !left.is_empty() && left.chars().all(|c| c.is_ascii_digit()) && !right.is_empty() {
                // «02 - Artist - Title»: номер трека перед первым разделителем.
                return parse_from_filename(right);
            }
            if !left.is_empty() && !right.is_empty() {
                return (strip_track_prefix(right), strip_track_prefix(left));
            }
        }
    }
    (strip_track_prefix(stem), String::new())
}

/// Длина ID3v2-тега по его 10-байтовому заголовку: 10 + размер (synchsafe) + футер v2.4.
fn id3v2_total_len(head: &[u8]) -> Option<usize> {
    if head.len() < 10 || &head[..3] != b"ID3" || head[3] == 0xFF || head[4] == 0xFF {
        return None;
    }
    if head[6..10].iter().any(|b| b & 0x80 != 0) {
        return None;
    }
    let size = ((head[6] as usize & 0x7F) << 21)
        | ((head[7] as usize & 0x7F) << 14)
        | ((head[8] as usize & 0x7F) << 7)
        | (head[9] as usize & 0x7F);
    let footer = if head[3] == 4 && head[5] & 0x10 != 0 { 10 } else { 0 };
    Some(10 + size + footer)
}

/// Убирает повторные ID3v2-теги, идущие сразу за первым (первый тег остаётся как есть).
fn strip_duplicate_id3(data: &[u8]) -> Vec<u8> {
    let Some(first) = id3v2_total_len(data) else {
        return data.to_vec();
    };
    let mut pos = first;
    while let Some(len) = id3v2_total_len(&data[pos..]) {
        pos += len;
    }
    if pos == first {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(data.len() - (pos - first));
    out.extend_from_slice(&data[..first]);
    out.extend_from_slice(&data[pos..]);
    out
}

/// Есть ли в MP3 сразу после первого ID3v2-тега ещё один — такие дубли lofty склеивает,
/// и кадры второго тега (часто с битой кодировкой) перезаписывают нормальные поля первого.
fn has_duplicate_id3(path: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 10];
    if f.read_exact(&mut head).is_err() {
        return false;
    }
    let Some(first) = id3v2_total_len(&head) else {
        return false;
    };
    if f.seek(SeekFrom::Start(first as u64)).is_err() {
        return false;
    }
    let mut next = [0u8; 10];
    matches!(f.read_exact(&mut next), Ok(())) && &next[..3] == b"ID3"
}

/// Читает теги через lofty. Для MP3 с несколькими подряд идущими ID3v2-тегами
/// разбирается только первый тег — как это делают Windows и ffmpeg.
fn read_tagged(path: &Path) -> Option<lofty::file::TaggedFile> {
    let is_mp3 = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("mp3"));
    if is_mp3 && has_duplicate_id3(path) {
        if let Ok(data) = fs::read(path) {
            let cleaned = strip_duplicate_id3(&data);
            if let Ok(probe) = lofty::probe::Probe::new(std::io::Cursor::new(cleaned)).guess_file_type() {
                if let Ok(tagged) = probe.read() {
                    return Some(tagged);
                }
            }
        }
    }
    lofty::read_from_path(path).ok()
}

/// Записывает название, исполнителя и (опционально) альбом в теги файла.
/// Перед записью в MP3 с несколькими ID3v2-тегами лишние теги вырезаются из файла,
/// чтобы lofty не склеивал их и не портил поля.
pub fn write_tags(path: &Path, title: &str, artist: &str, album: Option<&str>) -> Result<(), String> {
    let title = title.trim();
    let artist = artist.trim();
    if title.is_empty() {
        return Err("Название не может быть пустым".into());
    }
    let is_mp3 = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("mp3"));
    if is_mp3 && has_duplicate_id3(path) {
        let data = fs::read(path).map_err(|e| format!("Не удалось прочитать файл: {e}"))?;
        let cleaned = strip_duplicate_id3(&data);
        if cleaned.len() != data.len() {
            let tmp = path.with_extension("vkm_tmp");
            fs::write(&tmp, &cleaned).map_err(|e| format!("Не удалось записать файл: {e}"))?;
            if let Err(e) = fs::rename(&tmp, path) {
                let _ = fs::remove_file(&tmp);
                return Err(format!("Не удалось заменить файл: {e}"));
            }
        }
    }
    let mut tagged = lofty::read_from_path(path).map_err(|e| format!("Не удалось прочитать теги: {e}"))?;
    if tagged.tags().is_empty() {
        let tt = tagged.primary_tag_type();
        tagged.insert_tag(lofty::tag::Tag::new(tt));
    }
    let tag_types: Vec<lofty::tag::TagType> = tagged.tags().iter().map(|t| t.tag_type()).collect();
    for tt in tag_types {
        if let Some(tag) = tagged.tag_mut(tt) {
            tag.set_title(title.to_string());
            tag.set_artist(artist.to_string());
            if let Some(a) = album {
                let a = a.trim();
                if a.is_empty() {
                    tag.remove_album();
                } else {
                    tag.set_album(a.to_string());
                }
            }
        }
    }
    let opts = lofty::config::WriteOptions::new().use_id3v23(true);
    tagged.save_to_path(path, opts).map_err(|e| format!("Не удалось сохранить теги: {e}"))?;
    Ok(())
}

fn analyze_file(c: &Candidate) -> Option<Track> {
    let stem = c.full_path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let (ft_title, ft_artist) = parse_from_filename(&stem);

    let tagged = read_tagged(&c.full_path)?;

    let duration_ms = tagged.properties().duration().as_millis() as u64;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let mut title = String::new();
    let mut artist = String::new();
    let mut album = String::new();
    let mut track_no: Option<u32> = None;
    let mut has_embedded_art = false;

    if let Some(tag) = tag {
        title = tag.title().map(|v| v.trim().to_string()).unwrap_or_default();
        artist = tag.artist().map(|v| v.trim().to_string()).unwrap_or_default();
        album = tag.album().map(|v| v.trim().to_string()).unwrap_or_default();
        track_no = tag.track();
        has_embedded_art = !tag.pictures().is_empty();
    }

    if title.is_empty() {
        title = if ft_title.is_empty() { stem.clone() } else { ft_title };
    }
    if artist.is_empty() {
        artist = ft_artist;
    }

    let cover = if has_embedded_art {
        CoverKind::Embedded
    } else if let Some(file) = &c.folder_cover {
        CoverKind::Folder { file: file.clone() }
    } else {
        CoverKind::None
    };

    Some(Track {
        id: hash_id(&c.rel_path),
        title,
        artist,
        album,
        duration_ms,
        rel_path: c.rel_path.clone(),
        folder: c.folder.clone(),
        cover,
        mtime: c.mtime,
        size: c.size,
        track_no,
    })
}

fn load_cache(cache_path: &Path, music_dir: &str) -> IndexCache {
    let Ok(text) = fs::read_to_string(cache_path) else {
        return IndexCache::empty();
    };
    match serde_json::from_str::<IndexCache>(&text) {
        Ok(c) if c.version == CACHE_VERSION && c.music_dir == music_dir => c,
        _ => IndexCache::empty(),
    }
}

fn save_cache(cache_path: &Path, cache: &IndexCache) {
    if let Some(parent) = cache_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(cache) {
        let tmp = cache_path.with_extension("json.tmp");
        if fs::write(&tmp, text).is_ok() {
            let _ = fs::rename(&tmp, cache_path);
        }
    }
}

/// Полное сканирование папки. Возвращает треки в естественном порядке путей и список ошибок.
pub fn scan_tracks(music_dir: &Path, cache_path: &Path) -> (Vec<Track>, Vec<String>) {
    let mut errors: Vec<String> = Vec::new();
    if music_dir.as_os_str().is_empty() || !music_dir.is_dir() {
        errors.push(format!("Папка с музыкой не найдена: {}", music_dir.display()));
        return (Vec::new(), errors);
    }

    let music_dir_str = fs::canonicalize(music_dir)
        .unwrap_or_else(|_| music_dir.to_path_buf())
        .to_string_lossy()
        .to_string();
    let old_cache = load_cache(cache_path, &music_dir_str);

    // Собираем файлы.
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut folder_covers: HashMap<String, Option<String>> = HashMap::new();
    let walker = walkdir::WalkDir::new(music_dir)
        .follow_links(true)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| !is_hidden_entry(e));

    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                if errors.len() < 30 {
                    errors.push(format!("Ошибка обхода: {e}"));
                }
                continue;
            }
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
        if !AUDIO_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(rel) = path.strip_prefix(music_dir) else {
            continue;
        };
        let rel_path = rel.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/");
        let folder = rel
            .parent()
            .map(|p| p.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/"))
            .unwrap_or_default();
        let dir = path.parent().unwrap_or(music_dir);
        let folder_cover = folder_covers
            .entry(dir.to_string_lossy().to_string())
            .or_insert_with(|| find_folder_cover(dir))
            .clone();
        let (mtime, size) = file_mtime_size(path);
        candidates.push(Candidate { full_path: path.to_path_buf(), rel_path, folder, mtime, size, folder_cover });
    }

    // Анализ: кеш + параллельная обработка новых файлов.
    let mut results: Vec<Option<Track>> = vec![None; candidates.len()];
    let mut to_analyze: Vec<usize> = Vec::new();
    for (i, c) in candidates.iter().enumerate() {
        if let Some(entry) = old_cache.entries.get(&c.rel_path) {
            if entry.mtime == c.mtime && entry.size == c.size {
                let mut t = entry.track.clone();
                t.id = hash_id(&c.rel_path);
                t.rel_path = c.rel_path.clone();
                t.folder = c.folder.clone();
                // Обложка из папки (cover.jpg и т.п.) могла появиться позже — перепроверяем.
                // Встроенная обложка хранится в самом файле и от папки не зависит.
                if t.cover != CoverKind::Embedded {
                    t.cover = match &c.folder_cover {
                        Some(file) => CoverKind::Folder { file: file.clone() },
                        None => CoverKind::None,
                    };
                }
                results[i] = Some(t);
                continue;
            }
        }
        to_analyze.push(i);
    }

    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
    let chunk_size = to_analyze.len().div_ceil(threads).max(1);
    let analyzed: Vec<(usize, Track)> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in to_analyze.chunks(chunk_size) {
            let cand = &candidates;
            handles.push(scope.spawn(move || {
                let mut out = Vec::new();
                for &i in chunk {
                    if let Some(t) = analyze_file(&cand[i]) {
                        out.push((i, t));
                    }
                }
                out
            }));
        }
        let mut all = Vec::new();
        for h in handles {
            if let Ok(mut v) = h.join() {
                all.append(&mut v);
            }
        }
        all
    });
    for (i, t) in analyzed {
        results[i] = Some(t);
    }

    let mut tracks: Vec<Track> = results.into_iter().flatten().collect();
    tracks.sort_by(|a, b| crate::util::natural_cmp(&a.rel_path, &b.rel_path));

    // Обновляем кеш только актуальными записями.
    let mut new_cache = IndexCache { music_dir: music_dir_str, ..IndexCache::empty() };
    for t in &tracks {
        new_cache.entries.insert(
            t.rel_path.clone(),
            CacheEntry { mtime: t.mtime, size: t.size, track: t.clone() },
        );
    }
    save_cache(cache_path, &new_cache);

    (tracks, errors)
}

/// Загружает обложку трека: встроенную из тегов или файл из папки с музыкой.
pub fn load_cover(track: &Track, music_dir: &Path) -> Option<CoverBytes> {
    match &track.cover {
        CoverKind::None => None,
        CoverKind::Folder { file } => {
            let dir = if track.folder.is_empty() { music_dir.to_path_buf() } else { music_dir.join(track.folder.replace('/', std::path::MAIN_SEPARATOR_STR)) };
            let path = dir.join(file);
            let data = fs::read(&path).ok()?;
            let mime = crate::util::image_mime_for_ext(Path::new(file).extension().and_then(|e| e.to_str()).unwrap_or(""))
                .unwrap_or_else(|| image_mime_for_bytes(&data));
            Some(CoverBytes { data, mime: mime.to_string() })
        }
        CoverKind::Embedded => {
            let full = music_dir.join(track.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
            let tagged = lofty::read_from_path(&full).ok()?;
            // Сначала основной тег, потом остальные.
            let mut tags: Vec<&lofty::tag::Tag> = Vec::new();
            if let Some(t) = tagged.primary_tag() {
                tags.push(t);
            }
            for t in tagged.tags() {
                if !tags.iter().any(|x| std::ptr::eq(*x, t)) {
                    tags.push(t);
                }
            }
            for tag in tags {
                if let Some(pic) = tag.pictures().first() {
                    let data = pic.data().to_vec();
                    if data.is_empty() {
                        continue;
                    }
                    let mime = pic
                        .mime_type()
                        .map(|m| m.to_string())
                        .filter(|m| m.starts_with("image/"))
                        .unwrap_or_else(|| image_mime_for_bytes(&data).to_string());
                    return Some(CoverBytes { data, mime });
                }
            }
            None
        }
    }
}

#[allow(dead_code)]
pub fn audio_mime(track: &Track) -> &'static str {
    audio_mime_for_path(Path::new(&track.rel_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_parsing() {
        assert_eq!(parse_from_filename("Artist - Title"), ("Title".into(), "Artist".into()));
        assert_eq!(parse_from_filename("01. Artist - Title"), ("Title".into(), "Artist".into()));
        assert_eq!(parse_from_filename("02 - Artist - Title"), ("Title".into(), "Artist".into()));
        assert_eq!(parse_from_filename("Просто название"), ("Просто название".into(), String::new()));
        assert_eq!(parse_from_filename("01. Первый трек"), ("Первый трек".into(), String::new()));
        assert_eq!(parse_from_filename("A – B"), ("B".into(), "A".into()));
    }

    #[test]
    fn duplicate_id3_tags_stripped() {
        // Первый тег: 10 + 4 байта, второй: 10 + 2 байта, затем «аудио».
        let mut data = Vec::new();
        data.extend_from_slice(b"ID3\x03\x00\x00\x00\x00\x00\x04ABCD");
        data.extend_from_slice(b"ID3\x04\x00\x00\x00\x00\x00\x02XY");
        data.extend_from_slice(b"\xff\xfb\x90\x00audio");
        assert_eq!(id3v2_total_len(&data), Some(14));
        let out = strip_duplicate_id3(&data);
        assert!(out.starts_with(b"ID3\x03\x00\x00\x00\x00\x00\x04ABCD"));
        assert!(out.ends_with(b"\xff\xfb\x90\x00audio"));
        assert_eq!(out.len(), data.len() - 12);
        // Один тег не меняется.
        let single = &data[..14];
        assert_eq!(strip_duplicate_id3(single), single);
    }
}
