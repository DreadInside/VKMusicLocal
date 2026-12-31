//! Альбомы пользователя: HTML-файлы в папке `альбомы` рядом с exe.
//!
//! Формат (канонический):
//! ```html
//! <!doctype html>
//! <html lang="ru">
//! <head>
//! <meta charset="utf-8">
//! <title>Название</title>
//! </head>
//! <body>
//! <img src="cover.jpg" alt="Название">
//! <ul>
//! <li>Исполнитель - Название.mp3</li>
//! </ul>
//! </body>
//! </html>
//! ```
//! Первое изображение в файле (до списка) становится иконкой альбома.
//! При чтении поддерживаются и «сырые» списки строк без тегов.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use base64::Engine as _;
use serde::Serialize;

use crate::config::{self, AlbumConfig};
use crate::library::{CoverBytes, Track};
use crate::util::{find_ci, hash_id, html_escape, html_unescape, image_mime_for_bytes, image_mime_for_ext};

#[derive(Clone, Debug, Serialize)]
pub struct AlbumItem {
    pub raw: String,
    pub track_id: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Album {
    pub id: String,
    pub file: String,
    pub name: String,
    pub has_cover: bool,
    pub items: Vec<AlbumItem>,
    #[serde(skip)]
    pub cover: Option<CoverBytes>,
    #[serde(skip)]
    #[allow(dead_code)]
    pub cover_tag: Option<String>,
}

impl Album {
    /// Идентификаторы треков альбома в порядке следования.
    #[allow(dead_code)]
    pub fn track_ids(&self) -> Vec<String> {
        self.items.iter().filter_map(|i| i.track_id.clone()).collect()
    }
}

pub fn album_id_for_file(file_name: &str) -> String {
    hash_id(&file_name.to_lowercase())
}

/// Проверка, что имя файла — безопасное имя внутри папки альбомов.
pub fn safe_album_file(file: &str) -> Option<String> {
    let p = Path::new(file);
    if p.file_name().and_then(|s| s.to_str()) != Some(file) || file.contains(['/', '\\']) {
        return None;
    }
    let ext = p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase())?;
    if ext != "html" && ext != "htm" {
        return None;
    }
    Some(file.to_string())
}

/// Приводит название альбома к безопасному имени файла (без расширения).
pub fn sanitize_album_name(name: &str) -> Option<String> {
    let mut out = String::new();
    for ch in name.trim().chars() {
        match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => out.push(' '),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    let mut collapsed = String::new();
    let mut prev_space = false;
    for ch in out.chars() {
        let is_space = ch.is_whitespace();
        if is_space && prev_space {
            continue;
        }
        collapsed.push(if is_space { ' ' } else { ch });
        prev_space = is_space;
    }
    let mut name = collapsed.trim().trim_end_matches(['.', ' ']).trim().to_string();
    if name.chars().count() > 80 {
        name = name.chars().take(80).collect::<String>().trim_end_matches(['.', ' ']).to_string();
    }
    if name.is_empty() {
        return None;
    }
    let upper = name.to_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9"];
    if reserved.contains(&upper.as_str()) {
        name = format!("_{name}");
    }
    Some(name)
}

pub fn render_album_html(name: &str, cover_tag: Option<&str>, raw_items: &[String]) -> String {
    let mut s = String::new();
    s.push_str("<!doctype html>\n<html lang=\"ru\">\n<head>\n<meta charset=\"utf-8\">\n<title>");
    s.push_str(&html_escape(name));
    s.push_str("</title>\n</head>\n<body>\n");
    if let Some(tag) = cover_tag {
        s.push_str(tag.trim());
        s.push('\n');
    }
    s.push_str("<ul>\n");
    for item in raw_items {
        s.push_str("<li>");
        s.push_str(&html_escape(item));
        s.push_str("</li>\n");
    }
    s.push_str("</ul>\n</body>\n</html>\n");
    s
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Значение атрибута внутри тега (например, src="...").
fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let chars: Vec<char> = tag.chars().collect();
    let mut i = 0;
    // пропускаем имя тега
    while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '>' {
        i += 1;
    }
    loop {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() || chars[i] == '>' || chars[i] == '/' {
            return None;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' && chars[i] != '>' {
            i += 1;
        }
        let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i < chars.len() && chars[i] == '=' {
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            let quote = if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') { Some(chars[i]) } else { None };
            if quote.is_some() {
                i += 1;
            }
            let vstart = i;
            match quote {
                Some(q) => {
                    while i < chars.len() && chars[i] != q {
                        i += 1;
                    }
                }
                None => {
                    while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '>' {
                        i += 1;
                    }
                }
            }
            let value: String = chars[vstart..i].iter().collect();
            if quote.is_some() && i < chars.len() {
                i += 1;
            }
            if name == attr {
                return Some(html_unescape(&value));
            }
        }
    }
}

fn load_cover_from_src(src: &str, albums_dir: &Path) -> Option<CoverBytes> {
    let src = src.trim();
    if src.is_empty() {
        return None;
    }
    let lower = src.to_ascii_lowercase();
    if lower.starts_with("data:") {
        let comma = src.find(',')?;
        let meta = &src[5..comma];
        let payload = &src[comma + 1..];
        let is_base64 = meta.to_ascii_lowercase().contains(";base64");
        if !is_base64 {
            return None;
        }
        let mime = meta.split(';').next().unwrap_or("image/jpeg").trim().to_string();
        let clean: String = payload.chars().filter(|c| !c.is_whitespace()).collect();
        let data = base64::engine::general_purpose::STANDARD.decode(clean.as_bytes()).ok()?;
        if data.is_empty() {
            return None;
        }
        let mime = if mime.starts_with("image/") { mime } else { image_mime_for_bytes(&data).to_string() };
        return Some(CoverBytes { data, mime });
    }
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//") {
        return None;
    }
    // Относительный путь внутри папки альбомов.
    let clean = src.split(['?', '#']).next().unwrap_or(src);
    let decoded = percent_decode(clean).replace('\\', "/");
    let mut path = albums_dir.to_path_buf();
    for comp in decoded.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        if comp == ".." || comp.contains(':') {
            return None;
        }
        path.push(comp);
    }
    if !path.is_file() {
        return None;
    }
    let meta = fs::metadata(&path).ok()?;
    if meta.len() > 16 * 1024 * 1024 {
        return None;
    }
    let data = fs::read(&path).ok()?;
    if data.is_empty() {
        return None;
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let mime = image_mime_for_ext(ext).unwrap_or_else(|| image_mime_for_bytes(&data)).to_string();
    Some(CoverBytes { data, mime })
}

struct ParsedContent {
    name: String,
    cover: Option<CoverBytes>,
    cover_tag: Option<String>,
    raws: Vec<String>,
}

fn find_first_img(content: &str) -> Option<(usize, String)> {
    let pos = find_ci(content, "<img")?;
    let mut quote: Option<char> = None;
    for (i, ch) in content[pos..].char_indices() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                } else if ch == '>' {
                    return Some((pos, content[pos..=pos + i].to_string()));
                }
            }
        }
    }
    None
}

fn find_tag_text_ci(content: &str, open: &str, close: &str) -> Option<String> {
    let start = find_ci(content, open)?;
    let after_open = start + open.len();
    let gt = content[after_open..].find('>')? + after_open + 1;
    let close_pos = find_ci(&content[gt..], close)? + gt;
    Some(content[gt..close_pos].to_string())
}

fn find_first_of_ci(content: &str, needles: &[&str]) -> Option<usize> {
    needles.iter().filter_map(|n| find_ci(content, n)).min()
}

fn parse_content(content: &str, file: &Path, albums_dir: &Path) -> ParsedContent {
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("Альбом").to_string();
    let mut name = find_tag_text_ci(content, "<title", "</title")
        .map(|t| html_unescape(&strip_tags_owned(&t)).trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| stem.clone());

    // Обложка: первое изображение, стоящее до списка.
    let mut cover_tag: Option<String> = None;
    let mut cover: Option<CoverBytes> = None;
    if let Some((img_pos, tag)) = find_first_img(content) {
        let list_pos = find_first_of_ci(content, &["<li", "<ul", "<ol"]);
        let before_list = list_pos.map(|p| img_pos < p).unwrap_or(true);
        if before_list {
            if let Some(src) = extract_attr(&tag, "src") {
                cover = load_cover_from_src(&src, albums_dir);
                if cover.is_some() {
                    cover_tag = Some(tag);
                }
            }
        }
    }

    // Элементы списка.
    let mut raws: Vec<String> = Vec::new();
    if find_ci(content, "<li").is_some() {
        let lower = content.to_lowercase();
        let mut search_from = 0usize;
        while let Some(rel) = lower[search_from..].find("<li") {
            let li_pos = search_from + rel;
            let Some(gt_rel) = content[li_pos..].find('>') else { break };
            let body_start = li_pos + gt_rel + 1;
            let close_rel = find_ci(&content[body_start..], "</li");
            let body_end = match close_rel {
                Some(c) => body_start + c,
                None => content.len(),
            };
            let inner = &content[body_start..body_end];
            let text = html_unescape(&strip_tags_owned(inner)).trim().to_string();
            if !text.is_empty() {
                raws.push(text);
            }
            if close_rel.is_none() {
                break;
            }
            // продолжаем после </li>
            search_from = match content[body_end..].find('>') {
                Some(g) => body_end + g + 1,
                None => break,
            };
        }
    } else {
        // Сырой список: строки текста без тегов.
        let mut text = content.to_string();
        for (open, close) in [("<head", "</head>"), ("<script", "</script>"), ("<style", "</style>")] {
            loop {
                let Some(s) = find_ci(&text, open) else { break };
                let Some(e) = find_ci(&text[s..], close) else { break };
                let end = e + s;
                let cut_to = text[end..].find('>').map(|g| end + g + 1).unwrap_or(text.len());
                text.replace_range(s..cut_to, "");
            }
        }
        let plain = html_unescape(&strip_tags_owned(&text));
        for line in plain.lines() {
            let line = line.trim().trim_start_matches(['-', '*', '•', '·']).trim();
            if !line.is_empty() {
                raws.push(line.to_string());
            }
        }
    }

    if find_ci(content, "<title").is_none() {
        name = stem;
    }
    ParsedContent { name, cover, cover_tag, raws }
}

fn strip_tags_owned(s: &str) -> String {
    crate::util::strip_tags(s)
}

fn parse_album_file(file: &Path, albums_dir: &Path) -> Option<Album> {
    let content = fs::read(file).ok()?;
    let content = String::from_utf8_lossy(&content).to_string();
    let file_name = file.file_name()?.to_string_lossy().to_string();
    let parsed = parse_content(&content, file, albums_dir);
    Some(Album {
        id: album_id_for_file(&file_name),
        file: file_name,
        name: parsed.name,
        has_cover: parsed.cover.is_some(),
        items: parsed.raws.into_iter().map(|raw| AlbumItem { raw, track_id: None }).collect(),
        cover: parsed.cover,
        cover_tag: parsed.cover_tag,
    })
}

/// Загружает альбомы старого формата — HTML-файлы из папки `альбомы` (нужно только для импорта).
fn load_legacy_albums(albums_dir: &Path) -> Vec<Album> {
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(albums_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
            if ext == "html" || ext == "htm" {
                files.push(path);
            }
        }
    }
    files.sort_by(|a, b| crate::util::natural_cmp(&a.file_name().unwrap_or_default().to_string_lossy(), &b.file_name().unwrap_or_default().to_string_lossy()));
    files.iter().filter_map(|p| parse_album_file(p, albums_dir)).collect()
}

// ---------- Альбомы в config.toml ([[albums]]) ----------

fn cover_to_data_uri(c: &CoverBytes) -> String {
    format!("data:{};base64,{}", c.mime, base64::engine::general_purpose::STANDARD.encode(&c.data))
}

fn cover_from_data_uri(s: &str) -> Option<CoverBytes> {
    let rest = s.trim().strip_prefix("data:")?;
    let (meta, payload) = rest.split_once(',')?;
    let mime = meta.strip_suffix(";base64")?.trim().to_string();
    let data = base64::engine::general_purpose::STANDARD.decode(payload.trim()).ok()?;
    if data.is_empty() {
        return None;
    }
    let mime = if mime.is_empty() { image_mime_for_bytes(&data).to_string() } else { mime };
    Some(CoverBytes { data, mime })
}

/// Индексы валидных записей (с непустым названием) и их стабильные id.
fn valid_with_ids(cfgs: &[AlbumConfig]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (i, c) in cfgs.iter().enumerate() {
        let name = c.name.trim();
        if name.is_empty() {
            continue;
        }
        let low = format!("{}.html", name.to_lowercase());
        let mut id = hash_id(&low);
        if !seen.insert(id.clone()) {
            id = hash_id(&format!("{low}#{i}"));
            seen.insert(id.clone());
        }
        out.push((i, id));
    }
    out
}

fn config_index_for_id(cfgs: &[AlbumConfig], album_id: &str) -> Option<usize> {
    valid_with_ids(cfgs).into_iter().find(|(_, id)| id == album_id).map(|(i, _)| i)
}

fn album_from_config(cfg: &AlbumConfig, id: String) -> Option<Album> {
    let name = cfg.name.trim();
    if name.is_empty() {
        return None;
    }
    let cover = cfg.cover.as_deref().and_then(cover_from_data_uri);
    Some(Album {
        id,
        file: "config.toml".to_string(),
        name: name.to_string(),
        has_cover: cover.is_some(),
        items: cfg
            .tracks
            .iter()
            .map(|raw| AlbumItem { raw: raw.trim().to_string(), track_id: None })
            .filter(|it| !it.raw.is_empty())
            .collect(),
        cover,
        cover_tag: None,
    })
}

/// Альбомы из раздела `[[albums]]` config.toml.
pub fn load_albums_from_config(cfgs: &[AlbumConfig]) -> Vec<Album> {
    valid_with_ids(cfgs)
        .into_iter()
        .filter_map(|(i, id)| album_from_config(&cfgs[i], id))
        .collect()
}

fn is_album_name_taken(cfgs: &[AlbumConfig], name: &str) -> bool {
    let low = name.trim().to_lowercase();
    cfgs.iter().any(|c| !c.name.trim().is_empty() && c.name.trim().to_lowercase() == low)
}

/// Создаёт новый альбом в списке `[[albums]]` и возвращает его id.
pub fn create_album(cfgs: &mut Vec<AlbumConfig>, name: &str, tracks: &[&Track]) -> Result<String, String> {
    let name = sanitize_album_name(name).ok_or_else(|| "Введите название альбома".to_string())?;
    if is_album_name_taken(cfgs, &name) {
        return Err(format!("Альбом «{name}» уже существует"));
    }
    let raws: Vec<String> = tracks.iter().map(|t| t.rel_path.clone()).collect();
    cfgs.push(AlbumConfig { name: name.clone(), tracks: raws, cover: None });
    let ids = valid_with_ids(cfgs);
    ids.last().map(|(_, id)| id.clone()).ok_or_else(|| "Не удалось создать альбом".to_string())
}

/// Добавляет треки в существующий альбом (без дубликатов). Возвращает количество добавленных.
pub fn append_tracks(
    cfgs: &mut Vec<AlbumConfig>,
    album_id: &str,
    new_tracks: &[&Track],
    all_tracks: &[Track],
) -> Result<usize, String> {
    let idx = config_index_for_id(cfgs, album_id).ok_or_else(|| "Альбом не найден".to_string())?;
    let ids = valid_with_ids(cfgs);
    let id = ids.iter().find(|(i, _)| *i == idx).map(|(_, id)| id.clone()).unwrap_or_default();
    let mut tmp_album = album_from_config(&cfgs[idx], id).ok_or_else(|| "Альбом не найден".to_string())?;
    resolve_albums(std::slice::from_mut(&mut tmp_album), all_tracks);
    let existing_ids: HashSet<String> = tmp_album.items.iter().filter_map(|i| i.track_id.clone()).collect();
    let mut raw_lookup: HashSet<String> = tmp_album.items.iter().map(|i| normalize_query(&i.raw)).collect();

    let mut added = 0usize;
    for t in new_tracks {
        if existing_ids.contains(&t.id) {
            continue;
        }
        let norm = normalize_query(&t.rel_path);
        if raw_lookup.contains(&norm) {
            continue;
        }
        raw_lookup.insert(norm);
        cfgs[idx].tracks.push(t.rel_path.clone());
        added += 1;
    }
    Ok(added)
}

/// Убирает треки из альбома (сами файлы и другие альбомы не затрагиваются).
pub fn remove_tracks(
    cfgs: &mut Vec<AlbumConfig>,
    album_id: &str,
    track_ids: &HashSet<String>,
    all_tracks: &[Track],
) -> Result<usize, String> {
    let idx = config_index_for_id(cfgs, album_id).ok_or_else(|| "Альбом не найден".to_string())?;
    let ids = valid_with_ids(cfgs);
    let id = ids.iter().find(|(i, _)| *i == idx).map(|(_, id)| id.clone()).unwrap_or_default();
    let mut tmp_album = album_from_config(&cfgs[idx], id).ok_or_else(|| "Альбом не найден".to_string())?;
    resolve_albums(std::slice::from_mut(&mut tmp_album), all_tracks);
    let mut kept: Vec<String> = Vec::new();
    let mut removed = 0usize;
    for item in &tmp_album.items {
        match item.track_id.as_ref() {
            Some(id) if track_ids.contains(id) => removed += 1,
            _ => kept.push(item.raw.clone()),
        }
    }
    if removed > 0 {
        cfgs[idx].tracks = kept;
    }
    Ok(removed)
}

/// Удаляет альбом из списка `[[albums]]`.
pub fn delete_album(cfgs: &mut Vec<AlbumConfig>, album_id: &str) -> Result<(), String> {
    let idx = config_index_for_id(cfgs, album_id).ok_or_else(|| "Альбом не найден".to_string())?;
    cfgs.remove(idx);
    Ok(())
}

/// Однократный импорт старых альбомов из папки `альбомы` в `config.toml`.
/// После успешного импорта папка удаляется, чтобы рядом с exe остался один файл настроек.
pub fn migrate_legacy_albums(app_dir: &Path, config_path: &Path) -> bool {
    let legacy_dir = app_dir.join("альбомы");
    if !legacy_dir.is_dir() {
        return false;
    }
    if !config::load_albums(config_path).is_empty() {
        return false;
    }
    let legacy = load_legacy_albums(&legacy_dir);
    if legacy.is_empty() {
        return false;
    }
    let mut cfgs: Vec<AlbumConfig> = Vec::new();
    for a in legacy {
        let name = a.name.trim().to_string();
        if name.is_empty() || cfgs.iter().any(|c: &AlbumConfig| c.name.to_lowercase() == name.to_lowercase()) {
            continue;
        }
        let tracks: Vec<String> = a
            .items
            .into_iter()
            .map(|i| i.raw.trim().to_string())
            .filter(|r| !r.is_empty())
            .collect();
        cfgs.push(AlbumConfig { name, tracks, cover: a.cover.as_ref().map(cover_to_data_uri) });
    }
    if cfgs.is_empty() {
        return false;
    }
    if config::save_albums(config_path, cfgs).is_err() {
        return false;
    }
    let _ = fs::remove_dir_all(&legacy_dir);
    true
}

fn normalize_query(s: &str) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in s.trim().replace('\\', "/").chars() {
        if ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
            }
            prev_space = true;
        } else {
            out.push(ch.to_ascii_lowercase());
            prev_space = false;
        }
    }
    out.trim().to_string()
}

/// Сопоставляет строки альбомов с треками библиотеки.
pub fn resolve_albums(albums: &mut [Album], tracks: &[Track]) {
    let mut by_rel: HashMap<String, String> = HashMap::new();
    let mut by_file: HashMap<String, String> = HashMap::new();
    let mut by_label: HashMap<String, String> = HashMap::new();
    let mut by_title: HashMap<String, String> = HashMap::new();

    for t in tracks {
        let id = t.id.clone();
        let rel = normalize_query(&t.rel_path);
        by_rel.entry(rel.clone()).or_insert_with(|| id.clone());
        if let Some(dot) = rel.rfind('.') {
            by_rel.entry(rel[..dot].to_string()).or_insert_with(|| id.clone());
        }
        let fname = rel.rsplit('/').next().unwrap_or(&rel).to_string();
        by_file.entry(fname.clone()).or_insert_with(|| id.clone());
        if let Some(dot) = fname.rfind('.') {
            by_file.entry(fname[..dot].to_string()).or_insert_with(|| id.clone());
        }
        let title = normalize_query(&t.title);
        let artist = normalize_query(&t.artist);
        by_title.entry(title.clone()).or_insert_with(|| id.clone());
        if !artist.is_empty() {
            by_label.entry(format!("{artist} - {title}")).or_insert_with(|| id.clone());
            by_label.entry(format!("{title} - {artist}")).or_insert_with(|| id.clone());
        }
    }

    for album in albums.iter_mut() {
        for item in album.items.iter_mut() {
            let q = normalize_query(&item.raw);
            if q.is_empty() {
                continue;
            }
            item.track_id = by_rel
                .get(&q)
                .or_else(|| by_file.get(&q))
                .or_else(|| by_label.get(&q))
                .or_else(|| by_title.get(&q))
                .cloned();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vkml_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn track(id: &str, rel: &str, title: &str, artist: &str) -> Track {
        Track {
            id: id.to_string(),
            title: title.to_string(),
            artist: artist.to_string(),
            album: String::new(),
            duration_ms: 1000,
            rel_path: rel.to_string(),
            folder: String::new(),
            cover: crate::library::CoverKind::None,
            mtime: 0,
            size: 0,
            track_no: None,
        }
    }

    #[test]
    fn sanitize_names() {
        assert_eq!(sanitize_album_name("  Мой: альбом? ").unwrap(), "Мой альбом");
        assert_eq!(sanitize_album_name("CON").unwrap(), "_CON");
        assert!(sanitize_album_name("   ").is_none());
        assert!(sanitize_album_name("...").is_none());
    }

    #[test]
    fn config_roundtrip_create_append_remove_delete() {
        let dir = tmp_dir("roundtrip");
        let cfg_path = dir.join("config.toml");
        let mut base = config::Config { ip: "192.168.1.5".into(), music_dir: "D:\\Music".into(), ..Default::default() };
        base.save(&cfg_path).unwrap();

        let tracks = vec![
            track("id1", "Rock/Artist - One.mp3", "One", "Artist"),
            track("id2", "Rock/Artist - Two.mp3", "Two", "Artist"),
            track("id3", "Pop/Singer - Three.mp3", "Three", "Singer"),
        ];
        let mut cfgs = config::load_albums(&cfg_path);
        let album_id = create_album(&mut cfgs, "Лучшее", &[&tracks[0]]).unwrap();
        assert!(create_album(&mut cfgs, "Лучшее", &[&tracks[1]]).is_err());
        config::save_albums(&cfg_path, cfgs).unwrap();

        let mut albums = load_albums_from_config(&config::load_albums(&cfg_path));
        resolve_albums(&mut albums, &tracks);
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].id, album_id);
        assert_eq!(albums[0].name, "Лучшее");
        assert_eq!(albums[0].track_ids(), vec!["id1".to_string()]);
        assert!(!albums[0].has_cover);

        // Добавляем два трека, один уже есть — дубликат игнорируется.
        let mut cfgs = config::load_albums(&cfg_path);
        let added = append_tracks(&mut cfgs, &album_id, &[&tracks[0], &tracks[2]], &tracks).unwrap();
        assert_eq!(added, 1);
        config::save_albums(&cfg_path, cfgs).unwrap();
        let mut albums = load_albums_from_config(&config::load_albums(&cfg_path));
        resolve_albums(&mut albums, &tracks);
        assert_eq!(albums[0].track_ids(), vec!["id1".to_string(), "id3".to_string()]);

        // Настройки сервера в том же файле не потерялись.
        let saved = config::Config::load_or_init(&cfg_path);
        assert_eq!(saved.ip, "192.168.1.5");
        assert_eq!(saved.music_dir, "D:\\Music");
        assert_eq!(saved.albums.len(), 1);

        // Сохранение настроек лаунчером не затирает альбомы, записанные сервером.
        let mut edit = saved.clone();
        edit.port = 9090;
        edit.albums.clear();
        edit.save(&cfg_path).unwrap();
        let after = config::Config::load_or_init(&cfg_path);
        assert_eq!(after.port, 9090);
        assert_eq!(after.albums.len(), 1);

        let mut cfgs = config::load_albums(&cfg_path);
        delete_album(&mut cfgs, &album_id).unwrap();
        config::save_albums(&cfg_path, cfgs).unwrap();
        assert!(config::load_albums(&cfg_path).is_empty());
        let text = fs::read_to_string(&cfg_path).unwrap();
        assert!(!text.contains("[[albums]]"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn track_can_be_in_multiple_albums_and_removed_from_one() {
        let dir = tmp_dir("multi");
        let cfg_path = dir.join("config.toml");
        let tracks = vec![
            track("id1", "Rock/Artist - One.mp3", "One", "Artist"),
            track("id2", "Pop/Singer - Two.mp3", "Two", "Singer"),
        ];
        let mut cfgs = Vec::new();
        let a1 = create_album(&mut cfgs, "Первый", &[&tracks[0], &tracks[1]]).unwrap();
        let a2 = create_album(&mut cfgs, "Второй", &[&tracks[0]]).unwrap();
        config::save_albums(&cfg_path, cfgs).unwrap();

        let mut albums = load_albums_from_config(&config::load_albums(&cfg_path));
        resolve_albums(&mut albums, &tracks);
        assert_eq!(albums.len(), 2);
        assert_eq!(albums.iter().find(|a| a.id == a1).unwrap().track_ids().len(), 2);
        assert_eq!(albums.iter().find(|a| a.id == a2).unwrap().track_ids(), vec!["id1".to_string()]);

        // Убираем трек из первого альбома — во втором он остаётся.
        let ids: HashSet<String> = ["id1".to_string()].into_iter().collect();
        let mut cfgs = config::load_albums(&cfg_path);
        let removed = remove_tracks(&mut cfgs, &a1, &ids, &tracks).unwrap();
        assert_eq!(removed, 1);
        config::save_albums(&cfg_path, cfgs).unwrap();
        let mut albums = load_albums_from_config(&config::load_albums(&cfg_path));
        resolve_albums(&mut albums, &tracks);
        assert_eq!(albums.iter().find(|a| a.id == a1).unwrap().track_ids(), vec!["id2".to_string()]);
        assert_eq!(albums.iter().find(|a| a.id == a2).unwrap().track_ids(), vec!["id1".to_string()]);
        // Повторное удаление — уже нечего убирать.
        let mut cfgs = config::load_albums(&cfg_path);
        assert_eq!(remove_tracks(&mut cfgs, &a1, &ids, &tracks).unwrap(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_html_albums_are_imported_into_config_and_folder_removed() {
        let dir = tmp_dir("legacy");
        let legacy_dir = dir.join("альбомы");
        fs::create_dir_all(&legacy_dir).unwrap();
        // Крошечный валидный PNG (1x1).
        let png: &[u8] = &[
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D', b'R', 0x00, 0x00, 0x00,
            0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A,
            b'I', b'D', b'A', b'T', 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4,
            0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
        ];
        fs::write(legacy_dir.join("icon.png"), png).unwrap();
        fs::write(
            legacy_dir.join("Хиты.html"),
            "<!doctype html><meta charset=\"utf-8\"><title>Хиты</title>\n<img src=\"icon.png\" alt=\"x\">\n<ul><li>Rock/Artist - One.mp3</li><li>Исполнитель - Название.mp3</li></ul>",
        )
        .unwrap();
        let cfg_path = dir.join("config.toml");
        config::Config::default().save(&cfg_path).unwrap();

        assert!(migrate_legacy_albums(&dir, &cfg_path));
        assert!(!legacy_dir.exists(), "старая папка альбомов должна быть удалена после импорта");
        let cfgs = config::load_albums(&cfg_path);
        assert_eq!(cfgs.len(), 1);
        assert_eq!(cfgs[0].name, "Хиты");
        assert!(cfgs[0].cover.as_deref().unwrap().starts_with("data:image/png;base64,"));

        let tracks = vec![
            track("id1", "Rock/Artist - One.mp3", "One", "Artist"),
            track("id2", "Rock/Artist - Two.mp3", "Two", "Artist"),
        ];
        let mut albums = load_albums_from_config(&cfgs);
        assert!(albums[0].has_cover, "обложка должна сохраниться в config.toml");
        assert_eq!(albums[0].cover.as_ref().unwrap().mime, "image/png");
        resolve_albums(&mut albums, &tracks);
        assert_eq!(albums[0].track_ids(), vec!["id1".to_string()]);

        // Повторный запуск миграции ничего не ломает.
        assert!(!migrate_legacy_albums(&dir, &cfg_path));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn duplicate_names_in_manual_config_get_unique_ids() {
        let tracks = vec![track("id1", "Rock/Artist - One.mp3", "One", "Artist")];
        let cfgs = vec![
            AlbumConfig { name: "Хиты".into(), tracks: vec!["Rock/Artist - One.mp3".into()], cover: None },
            AlbumConfig { name: "Хиты".into(), tracks: vec![], cover: None },
            AlbumConfig { name: "  ".into(), tracks: vec![], cover: None },
        ];
        let mut albums = load_albums_from_config(&cfgs);
        assert_eq!(albums.len(), 2);
        assert_ne!(albums[0].id, albums[1].id);
        resolve_albums(&mut albums, &tracks);
        assert_eq!(albums[0].track_ids(), vec!["id1".to_string()]);
    }
}
