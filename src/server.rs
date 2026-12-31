//! Встроенный HTTP-сервер: статика (вшита в exe), API библиотеки, стриминг аудио с Range.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Path as AxumPath, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_util::io::ReaderStream;

use crate::shared::Shared;

#[derive(RustEmbed)]
#[folder = "web/"]
struct Assets;

pub struct ServerHandle {
    shutdown: Option<oneshot::Sender<()>>,
    tasks: Vec<JoinHandle<()>>,
    /// Локальный HTTP-адрес (только 127.0.0.1) — для браузера на этом ПК.
    pub addr: SocketAddr,
    /// Публичный адрес TLS+mTLS+Кузнечик — для Android-клиента.
    pub public_addr: SocketAddr,
}

impl ServerHandle {
    /// Останавливает сервер и закрывает все соединения.
    pub fn stop(mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        for t in self.tasks.drain(..) {
            t.abort();
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        for t in self.tasks.drain(..) {
            t.abort();
        }
    }
}

fn bind_tcp(ip: Ipv4Addr, port: u16) -> Result<std::net::TcpListener, String> {
    let addr = SocketAddr::from((ip, port));
    let sock = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, Some(socket2::Protocol::TCP))
        .map_err(|e| format!("Не удалось создать сокет: {e}"))?;
    let _ = sock.set_reuse_address(false);
    sock.bind(&addr.into()).map_err(|e| bind_error(&e, ip, port))?;
    sock.listen(1024).map_err(|e| format!("Не удалось начать прослушивание: {e}"))?;
    sock.set_nonblocking(true).map_err(|e| format!("Ошибка сокета: {e}"))?;
    Ok(sock.into())
}

/// Запускает два листенера:
/// - локальный HTTP на `127.0.0.1:port` (браузер этого ПК, без шифрования);
/// - публичный TLS+mTLS+внутренний слой Кузнечика на `ip:https_port` (Android-клиент).
pub fn start_server(
    rt: &tokio::runtime::Handle,
    shared: Arc<Shared>,
    ip: Ipv4Addr,
    port: u16,
    https_port: u16,
) -> Result<ServerHandle, String> {
    if port == 0 {
        return Err("Порт должен быть в диапазоне 1–65535".into());
    }
    if https_port == 0 {
        return Err("HTTPS-порт должен быть в диапазоне 1–65535".into());
    }
    if https_port == port {
        return Err("Порт локального HTTP и HTTPS-порт должны различаться".into());
    }
    if !crate::config::is_local_ip(ip) {
        let list = crate::config::local_ipv4s().iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ");
        return Err(format!("IP {ip} не принадлежит этому компьютеру. Доступные адреса: {list}"));
    }

    let tls_config = crate::tls::build_server_config().map_err(|e| format!("TLS: {e}"))?;

    // Позволяет вызывать tokio API (TcpListener::from_std, spawn) с потока GUI.
    let _rt_guard = rt.enter();

    let local_ip = Ipv4Addr::LOCALHOST;
    let local_std = bind_tcp(local_ip, port)?;
    let local_listener = tokio::net::TcpListener::from_std(local_std).map_err(|e| format!("Ошибка сокета: {e}"))?;

    let public_std = bind_tcp(ip, https_port)?;
    let public_listener = tokio::net::TcpListener::from_std(public_std).map_err(|e| format!("Ошибка сокета: {e}"))?;

    let app = router(shared.clone());
    let (tx, rx) = oneshot::channel::<()>();
    let local_task = rt.spawn(async move {
        let _ = axum::serve(local_listener, app)
            .with_graceful_shutdown(async move {
                let _ = rx.await;
            })
            .await;
    });

    let acceptor = tokio_rustls::TlsAcceptor::from(tls_config);
    let public_task = rt.spawn(async move {
        loop {
            match public_listener.accept().await {
                Ok((tcp, peer)) => {
                    let acceptor = acceptor.clone();
                    // Ключ доступа берётся из общего состояния на каждое подключение:
                    // смена ключа в окне сервера действует сразу, без перезапуска.
                    let shared = shared.clone();
                    tokio::spawn(async move {
                        if let Err(e) = handle_public_conn(acceptor, tcp, shared, port).await {
                            eprintln!("[vkm] публичное соединение {peer}: {e}");
                        }
                    });
                }
                Err(_) => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    });

    Ok(ServerHandle {
        shutdown: Some(tx),
        tasks: vec![local_task, public_task],
        addr: SocketAddr::from((local_ip, port)),
        public_addr: SocketAddr::from((ip, https_port)),
    })
}

/// Принимает публичное соединение: TLS 1.3 + mTLS → внутренний слой (Кузнечик) → мост в локальный axum.
async fn handle_public_conn(
    acceptor: tokio_rustls::TlsAcceptor,
    tcp: tokio::net::TcpStream,
    shared: Arc<Shared>,
    local_port: u16,
) -> Result<(), String> {
    let psk = shared.psk();
    let _ = tcp.set_nodelay(true);
    let mut tls = tokio::time::timeout(Duration::from_secs(15), acceptor.accept(tcp))
        .await
        .map_err(|_| "таймаут TLS".to_string())?
        .map_err(|e| format!("TLS: {e}"))?;

    let keys = tokio::time::timeout(Duration::from_secs(15), crate::inner::server_handshake(&mut tls, &psk))
        .await
        .map_err(|_| "таймаут внутреннего рукопожатия".to_string())?
        .map_err(|e| format!("внутренний слой: {e}"))?;

    let upstream = tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, local_port))
        .await
        .map_err(|e| format!("локальный сервер недоступен: {e}"))?;
    let _ = upstream.set_nodelay(true);

    let (tls_r, tls_w) = tokio::io::split(tls);
    let (mut up_r, mut up_w) = upstream.into_split();
    let mut reader = crate::inner::FrameReader::new(tls_r, keys.c2s);
    let mut writer = crate::inner::FrameWriter::new(tls_w, keys.s2c);

    // Клиент → локальный сервер
    let c2s = tokio::spawn(async move {
        loop {
            match reader.read_frame().await {
                Ok(Some(data)) => {
                    if tokio::io::AsyncWriteExt::write_all(&mut up_w, &data).await.is_err() {
                        break;
                    }
                }
                _ => break,
            }
        }
        let _ = tokio::io::AsyncWriteExt::shutdown(&mut up_w).await;
    });

    // Локальный сервер → клиент
    let mut buf = vec![0u8; 32 * 1024];
    loop {
        match tokio::io::AsyncReadExt::read(&mut up_r, &mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                if writer.write_frame(&buf[..n]).await.is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    c2s.abort();
    Ok(())
}

fn bind_error(e: &std::io::Error, ip: Ipv4Addr, port: u16) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        AddrInUse => format!("Порт {port} уже занят другой программой"),
        PermissionDenied => format!("Нет прав на прослушивание {ip}:{port} (порт зарезервирован или запрещён Windows)"),
        AddrNotAvailable => format!("Адрес {ip} сейчас недоступен"),
        _ => format!("Не удалось занять {ip}:{port}: {e}"),
    }
}

fn router(shared: Arc<Shared>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/assets/{*path}", get(asset))
        .route("/fonts/{file}", get(font_asset))
        .route("/api/version", get(api_version))
        .route("/api/library", get(api_library))
        .route("/api/stream/{id}", get(api_stream))
        .route("/api/cover/{id}", get(api_cover))
        .route("/api/tracks/{id}/tags", post(api_update_tags))
        .route("/api/tracks/{id}/reveal", post(api_reveal_track))
        .route("/api/albums", post(api_create_album))
        .route("/api/albums/{id}/cover", get(api_album_cover))
        .route("/api/albums/{id}/tracks", post(api_append_tracks))
    .route("/api/albums/{id}/tracks/remove", post(api_remove_tracks))
        .route("/api/albums/{id}", delete(api_delete_album))
        .route("/api/rescan", post(api_rescan))
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .fallback(|| async { (StatusCode::NOT_FOUND, "Не найдено").into_response() })
        .with_state(shared)
}

fn mime_by_name(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

async fn index() -> Response {
    match Assets::get("index.html") {
        Some(f) => (
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            f.data.into_owned(),
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "index.html не встроен в сборку").into_response(),
    }
}

async fn asset(AxumPath(path): AxumPath<String>) -> Response {
    if path.contains("..") || path.contains('\\') {
        return (StatusCode::NOT_FOUND, "Не найдено").into_response();
    }
    let Some(f) = Assets::get(&format!("assets/{path}")) else {
        return (StatusCode::NOT_FOUND, "Не найдено").into_response();
    };
    (
        [
            (header::CONTENT_TYPE, mime_by_name(&path)),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        f.data.into_owned(),
    )
        .into_response()
}

async fn font_asset(AxumPath(file): AxumPath<String>) -> Response {
    if file.is_empty() || file.contains("..") || file.contains('/') || file.contains('\\') {
        return (StatusCode::NOT_FOUND, "Не найдено").into_response();
    }
    let Some(f) = Assets::get(&format!("fonts/{file}")) else {
        return (StatusCode::NOT_FOUND, "Не найдено").into_response();
    };
    (
        [
            (header::CONTENT_TYPE, mime_by_name(&file)),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        f.data.into_owned(),
    )
        .into_response()
}

async fn api_version(State(shared): State<Arc<Shared>>) -> Json<serde_json::Value> {
    let (scanned_at, scan_duration_ms) = shared.version_info();
    let (tracks, albums) = shared.stats();
    Json(json!({
        "scanned_at": scanned_at,
        "scan_duration_ms": scan_duration_ms,
        "tracks": tracks,
        "albums": albums,
    }))
}

fn json_error(code: StatusCode, msg: impl Into<String>) -> Response {
    (code, Json(json!({ "error": msg.into() }))).into_response()
}

async fn api_library(State(shared): State<Arc<Shared>>) -> Response {
    Json(shared.library()).into_response()
}

/// Разбор заголовка Range: `bytes=start-end`, `bytes=start-`, `bytes=-suffix`.
fn parse_range(header_value: &str, total: u64) -> Option<(u64, u64)> {
    if total == 0 {
        return None;
    }
    let rest = header_value.trim().strip_prefix("bytes=")?;
    let first = rest.split(',').next()?.trim();
    let (a, b) = first.split_once('-')?;
    let a = a.trim();
    let b = b.trim();
    if a.is_empty() {
        let n: u64 = b.parse().ok()?;
        if n == 0 {
            return None;
        }
        let len = n.min(total);
        Some((total - len, total - 1))
    } else {
        let start: u64 = a.parse().ok()?;
        if start >= total {
            return None;
        }
        let end = if b.is_empty() { total - 1 } else { b.parse::<u64>().ok()?.min(total - 1) };
        if start > end {
            None
        } else {
            Some((start, end))
        }
    }
}

async fn api_stream(
    State(shared): State<Arc<Shared>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
) -> Response {
    let Some(track) = shared.track(&id) else {
        return json_error(StatusCode::NOT_FOUND, "Трек не найден");
    };
    let full: PathBuf = shared.music_dir().join(track.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
    let Ok(meta) = tokio::fs::metadata(&full).await else {
        return json_error(StatusCode::NOT_FOUND, "Файл недоступен");
    };
    let total = meta.len();
    let mime = crate::util::audio_mime_for_path(&full);
    let Ok(mut file) = tokio::fs::File::open(&full).await else {
        return json_error(StatusCode::NOT_FOUND, "Файл недоступен");
    };

    let range_header = headers.get(header::RANGE).and_then(|v| v.to_str().ok()).map(|s| s.to_string());
    if let Some(h) = range_header {
        match parse_range(&h, total) {
            Some((start, end)) => {
                let len = end - start + 1;
                if file.seek(std::io::SeekFrom::Start(start)).await.is_err() {
                    return json_error(StatusCode::INTERNAL_SERVER_ERROR, "Ошибка чтения файла");
                }
                let stream = ReaderStream::new(file.take(len));
                return Response::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::CONTENT_TYPE, mime)
                    .header(header::ACCEPT_RANGES, "bytes")
                    .header(header::CONTENT_LENGTH, len.to_string())
                    .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{total}"))
                    .header(header::CACHE_CONTROL, "no-store")
                    .body(Body::from_stream(stream))
                    .unwrap();
            }
            None => {
                return Response::builder()
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header(header::CONTENT_RANGE, format!("bytes */{total}"))
                    .header(header::ACCEPT_RANGES, "bytes")
                    .body(Body::empty())
                    .unwrap();
            }
        }
    }

    let stream = ReaderStream::new(file);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total.to_string())
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(stream))
        .unwrap()
}

async fn api_cover(State(shared): State<Arc<Shared>>, AxumPath(id): AxumPath<String>) -> Response {
    let res = tokio::task::spawn_blocking(move || shared.cover(&id)).await.ok().flatten();
    match res {
        Some(cover) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, cover.mime.clone())
            .header(header::CACHE_CONTROL, "public, max-age=86400")
            .body(Body::from(cover.data.clone()))
            .unwrap(),
        None => json_error(StatusCode::NOT_FOUND, "Обложка не найдена"),
    }
}

async fn api_album_cover(State(shared): State<Arc<Shared>>, AxumPath(id): AxumPath<String>) -> Response {
    match shared.album_cover(&id) {
        Some(cover) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, cover.mime.clone())
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::from(cover.data))
            .unwrap(),
        None => json_error(StatusCode::NOT_FOUND, "Обложка не найдена"),
    }
}

#[derive(Deserialize)]
struct UpdateTagsReq {
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    album: Option<String>,
}

/// Меняет теги трека (название/исполнитель/альбом) и возвращает обновлённую библиотеку.
async fn api_update_tags(
    State(shared): State<Arc<Shared>>,
    AxumPath(id): AxumPath<String>,
    Json(req): Json<UpdateTagsReq>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let track = shared.update_track_tags(&id, &req.title, &req.artist, req.album.as_deref())?;
        Ok::<_, String>((track, shared.library()))
    })
    .await;
    match res {
        Ok(Ok((track, library))) => Json(json!({ "ok": true, "track": track, "library": library })).into_response(),
        Ok(Err(e)) => json_error(StatusCode::BAD_REQUEST, e),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {e}")),
    }
}

/// Открывает папку с треком в проводнике (Windows) и выделяет файл.
async fn api_reveal_track(State(shared): State<Arc<Shared>>, AxumPath(id): AxumPath<String>) -> Response {
    let res = tokio::task::spawn_blocking(move || -> Result<(), String> {
        let path = shared.track_path(&id).ok_or_else(|| "Трек не найден".to_string())?;
        if !path.is_file() {
            return Err(format!("Файл не найден: {}", path.display()));
        }
        reveal_in_explorer(&path)
    })
    .await;
    match res {
        Ok(Ok(())) => Json(json!({ "ok": true })).into_response(),
        Ok(Err(e)) => json_error(StatusCode::BAD_REQUEST, e),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {e}")),
    }
}

#[cfg(windows)]
fn reveal_in_explorer(path: &std::path::Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW: explorer.exe не должен мелькать консолью.
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .creation_flags(0x0800_0000)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Не удалось открыть проводник: {e}"))
}

#[cfg(not(windows))]
fn reveal_in_explorer(path: &std::path::Path) -> Result<(), String> {
    let _ = path;
    Err("Открытие в проводнике поддерживается только в Windows".into())
}

#[derive(Deserialize)]
struct CreateAlbumReq {
    name: String,
    #[serde(default)]
    track_ids: Vec<String>,
}

async fn api_create_album(State(shared): State<Arc<Shared>>, Json(req): Json<CreateAlbumReq>) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let id = shared.create_album(&req.name, &req.track_ids)?;
        Ok::<_, String>((id, shared.library().albums))
    })
    .await;
    match res {
        Ok(Ok((id, albums))) => Json(json!({ "ok": true, "id": id, "albums": albums })).into_response(),
        Ok(Err(e)) => json_error(StatusCode::BAD_REQUEST, e),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {e}")),
    }
}

#[derive(Deserialize)]
struct TrackIdsReq {
    #[serde(default)]
    track_ids: Vec<String>,
}

async fn api_append_tracks(
    State(shared): State<Arc<Shared>>,
    AxumPath(id): AxumPath<String>,
    Json(req): Json<TrackIdsReq>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let added = shared.append_album(&id, &req.track_ids)?;
        Ok::<_, String>((added, shared.library().albums))
    })
    .await;
    match res {
        Ok(Ok((added, albums))) => Json(json!({ "ok": true, "added": added, "albums": albums })).into_response(),
        Ok(Err(e)) => json_error(StatusCode::BAD_REQUEST, e),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {e}")),
    }
}

async fn api_remove_tracks(
    State(shared): State<Arc<Shared>>,
    AxumPath(id): AxumPath<String>,
    Json(req): Json<TrackIdsReq>,
) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let removed = shared.remove_from_album(&id, &req.track_ids)?;
        Ok::<_, String>((removed, shared.library().albums))
    })
    .await;
    match res {
        Ok(Ok((removed, albums))) => Json(json!({ "ok": true, "removed": removed, "albums": albums })).into_response(),
        Ok(Err(e)) => json_error(StatusCode::BAD_REQUEST, e),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {e}")),
    }
}

async fn api_delete_album(State(shared): State<Arc<Shared>>, AxumPath(id): AxumPath<String>) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        shared.delete_album(&id)?;
        Ok::<_, String>(shared.library().albums)
    })
    .await;
    match res {
        Ok(Ok(albums)) => Json(json!({ "ok": true, "albums": albums })).into_response(),
        Ok(Err(e)) => json_error(StatusCode::BAD_REQUEST, e),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {e}")),
    }
}

async fn api_rescan(State(shared): State<Arc<Shared>>) -> Response {
    let res = tokio::task::spawn_blocking(move || {
        let dir = shared.music_dir();
        let summary = shared.rescan(&dir);
        (summary, shared.library())
    })
    .await;
    match res {
        Ok((summary, library)) => Json(json!({ "ok": true, "summary": summary, "library": library })).into_response(),
        Err(e) => json_error(StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка сканирования: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_parsing() {
        assert_eq!(parse_range("bytes=0-499", 1000), Some((0, 499)));
        assert_eq!(parse_range("bytes=500-", 1000), Some((500, 999)));
        assert_eq!(parse_range("bytes=-200", 1000), Some((800, 999)));
        assert_eq!(parse_range("bytes=-5000", 1000), Some((0, 999)));
        assert_eq!(parse_range("bytes=0-99999", 1000), Some((0, 999)));
        assert_eq!(parse_range("bytes=1000-", 1000), None);
        assert_eq!(parse_range("bytes=5-2", 1000), None);
        assert_eq!(parse_range("items=0-5", 1000), None);
        assert_eq!(parse_range("bytes=0-0", 1), Some((0, 0)));
        assert_eq!(parse_range("bytes=0-", 0), None);
    }
}
