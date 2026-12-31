//! Мелкие утилиты: хеши, HTML-эскейпинг, MIME-типы, естественная сортировка.

use std::cmp::Ordering;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// 64-битный FNV-1a — стабильный идентификатор для путей и имён файлов.
pub fn fnv1a64(s: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Короткий hex-идентификатор (16 символов).
pub fn hash_id(s: &str) -> String {
    format!("{:016x}", fnv1a64(s))
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn html_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        if let Some(semi) = after.find(';') {
            let entity = &after[1..semi];
            let decoded: Option<String> = match entity {
                "amp" => Some("&".into()),
                "lt" => Some("<".into()),
                "gt" => Some(">".into()),
                "quot" => Some("\"".into()),
                "apos" => Some("'".into()),
                "nbsp" => Some(" ".into()),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32).map(|c| c.to_string())
                }
                _ if entity.starts_with('#') => {
                    entity[1..].parse::<u32>().ok().and_then(char::from_u32).map(|c| c.to_string())
                }
                _ => None,
            };
            if let Some(d) = decoded {
                out.push_str(&d);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &after[1..];
    }
    out.push_str(rest);
    out
}

/// Убирает HTML-теги из строки (грубо, но для `<li>` этого достаточно).
pub fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Регистронезависимый поиск подстроки, возвращает байтовый индекс.
pub fn find_ci(hay: &str, needle_lower: &str) -> Option<usize> {
    let h = hay.to_lowercase();
    // to_lowercase может менять длину строки, поэтому ищем по lowered-копии,
    // а индекс пересчитываем посимвольно.
    let pos = h.find(needle_lower)?;
    let mut lowered_len = 0usize;
    for (idx, ch) in hay.char_indices() {
        if lowered_len >= pos {
            return Some(idx);
        }
        lowered_len += ch.to_lowercase().map(|c| c.len_utf8()).sum::<usize>();
    }
    if lowered_len >= pos { Some(hay.len()) } else { None }
}

/// MIME-тип аудио по расширению файла.
pub fn audio_mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "m4a" | "mp4" => "audio/mp4",
        "aac" => "audio/aac",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "wma" => "audio/x-ms-wma",
        "ape" => "audio/ape",
        "aiff" | "aif" => "audio/aiff",
        _ => "application/octet-stream",
    }
}

pub fn image_mime_for_ext(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        "svg" => Some("image/svg+xml"),
        "avif" => Some("image/avif"),
        _ => None,
    }
}

pub fn image_mime_for_bytes(data: &[u8]) -> &'static str {
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if data.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if data.len() > 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        "image/webp"
    } else if data.starts_with(b"GIF8") {
        "image/gif"
    } else if data.len() > 2 && &data[0..2] == b"BM" {
        "image/bmp"
    } else {
        "image/jpeg"
    }
}

/// Естественное сравнение строк: числа внутри сравниваются как числа.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let a = a.to_lowercase();
    let b = b.to_lowercase();
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let (mut i, mut j) = (0usize, 0usize);
    while i < ab.len() && j < bb.len() {
        let ca = ab[i];
        let cb = bb[j];
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let (si, sj) = (i, j);
            while i < ab.len() && ab[i].is_ascii_digit() {
                i += 1;
            }
            while j < bb.len() && bb[j].is_ascii_digit() {
                j += 1;
            }
            let na = a[si..i].trim_start_matches('0');
            let nb = b[sj..j].trim_start_matches('0');
            let ord = na.len().cmp(&nb.len()).then_with(|| na.cmp(nb));
            if ord != Ordering::Equal {
                return ord;
            }
        } else {
            if ca != cb {
                return ca.cmp(&cb);
            }
            i += 1;
            j += 1;
        }
    }
    (ab.len() - i).cmp(&(bb.len() - j))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_stable() {
        assert_eq!(hash_id("Rock/a.mp3"), hash_id("Rock/a.mp3"));
        assert_ne!(hash_id("Rock/a.mp3"), hash_id("Rock/b.mp3"));
        assert_eq!(hash_id("x").len(), 16);
    }

    #[test]
    fn escape_roundtrip() {
        let s = "Rock & Roll <\"test\"> 'x'";
        assert_eq!(html_unescape(&html_escape(s)), s);
        assert_eq!(html_unescape("A&#39;B &amp; C"), "A'B & C");
        assert_eq!(html_unescape("&#1055;ривет"), "Привет");
    }

    #[test]
    fn strip_tags_works() {
        assert_eq!(strip_tags("<b>Hello</b> <i>world</i>"), "Hello world");
    }

    #[test]
    fn natural_order() {
        let mut v = vec!["track10.mp3", "track2.mp3", "track1.mp3"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, vec!["track1.mp3", "track2.mp3", "track10.mp3"]);
        assert_eq!(natural_cmp("a2b", "a10b"), Ordering::Less);
    }

    #[test]
    fn ci_find() {
        let s = "Привет Мир HELLO";
        let p = find_ci(s, "мир").unwrap();
        assert_eq!(&s[p..p + 6], "Мир");
        assert!(find_ci(s, "hello").is_some());
        assert!(find_ci(s, "zzz").is_none());
    }
}
