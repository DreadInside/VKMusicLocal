package com.vk.localmusic;

import android.content.Context;
import android.util.Log;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Локальный HTTP-прокси на 127.0.0.1: WebView обращается к нему как к обычному сайту,
 * а он туннелирует запросы к ПК (TLS + mTLS + Кузнечик) и кэширует прослушанные треки.
 */
public final class LocalProxy {
    private static final String TAG = "VkmlProxy";
    private final Context ctx;
    private final CacheStore cache;
    private ServerSocket server;
    private final ExecutorService pool = Executors.newCachedThreadPool();
    private final AtomicInteger port = new AtomicInteger(0);
    private volatile boolean running = false;

    public LocalProxy(Context ctx) {
        this.ctx = ctx.getApplicationContext();
        this.cache = new CacheStore(this.ctx);
    }

    public int start() throws IOException {
        server = new ServerSocket(0, 50, InetAddress.getByName("127.0.0.1"));
        port.set(server.getLocalPort());
        running = true;
        Thread accept = new Thread(() -> {
            while (running) {
                try {
                    Socket s = server.accept();
                    pool.submit(() -> handle(s));
                } catch (IOException e) {
                    if (running) Log.w(TAG, "accept: " + e.getMessage());
                }
            }
        }, "vkml-accept");
        accept.setDaemon(true);
        accept.start();
        return port.get();
    }

    public void stop() {
        running = false;
        try { if (server != null) server.close(); } catch (Exception ignored) { }
        pool.shutdownNow();
    }

    // ---------- Обработка запроса от WebView ----------

    private void handle(Socket sock) {
        try (Socket client = sock) {
            client.setSoTimeout(120000);
            BufferedInputStream in = new BufferedInputStream(client.getInputStream());
            OutputStream out = client.getOutputStream();
            Request req = readRequest(in);
            if (req == null) return;
            String base = req.target;
            int q = base.indexOf('?');
            if (q >= 0) base = base.substring(0, q);

            if ("GET".equals(req.method) && (base.equals("/") || base.equals("/index.html"))) {
                if (new Prefs(ctx).host().isEmpty()) {
                    writeFallback(out, "Сервер не настроен", "Укажите адрес и порт ПК в настройках, чтобы начать слушать музыку.");
                    return;
                }
            }
            if ("GET".equals(req.method) && base.startsWith("/api/stream/")) {
                handleStream(client, out, req, base.substring("/api/stream/".length()));
            } else if ("GET".equals(req.method) && base.startsWith("/api/cover/")) {
                handleCover(client, out, req, base.substring("/api/cover/".length()));
            } else if ("GET".equals(req.method) && base.equals("/api/library")) {
                handleLibrary(out, req);
            } else if ("GET".equals(req.method) && base.equals("/api/version")) {
                handleCachedJson(out, req, cache.versionFile());
            } else if ("GET".equals(req.method) && base.equals("/api/status")) {
                handleStatus(out);
            } else {
                forwardGeneric(out, req);
            }
        } catch (Exception e) {
            Log.w(TAG, "handle: " + e);
        }
    }

    private static final class Request {
        String method;
        String target;
        String version;
        List<String[]> headers = new ArrayList<>(); // [lower-case, value]
        byte[] body = new byte[0];

        String header(String lower) {
            for (String[] h : headers) if (h[0].equals(lower)) return h[1];
            return null;
        }
    }

    private static Request readRequest(InputStream in) throws IOException {
        ByteArrayOutputStream raw = new ByteArrayOutputStream();
        int state = 0;
        int b;
        while ((b = in.read()) >= 0) {
            raw.write(b);
            if (raw.size() > 131072) throw new IOException("Слишком большой заголовок запроса");
            if ((state == 0 || state == 2) && b == '\r') state++;
            else if ((state == 1 || state == 3) && b == '\n') {
                state++;
                if (state == 4) break;
            } else if (b == '\r') state = 1;
            else state = 0;
        }
        if (raw.size() == 0) return null;
        String head = new String(raw.toByteArray(), StandardCharsets.ISO_8859_1);
        String[] lines = head.split("\r\n");
        if (lines.length == 0) return null;
        String[] rl = lines[0].split(" ");
        if (rl.length < 2) return null;
        Request r = new Request();
        r.method = rl[0];
        r.target = rl[1];
        r.version = rl.length > 2 ? rl[2] : "HTTP/1.1";
        for (int i = 1; i < lines.length; i++) {
            int c = lines[i].indexOf(':');
            if (c <= 0) continue;
            r.headers.add(new String[]{lines[i].substring(0, c).trim().toLowerCase(Locale.ROOT), lines[i].substring(c + 1).trim()});
        }
        String cl = r.header("content-length");
        if (cl != null) {
            int n = Integer.parseInt(cl.trim());
            if (n > 8 * 1024 * 1024) throw new IOException("Слишком большое тело запроса");
            r.body = Crypto.readN(in, n);
        }
        return r;
    }

    // ---------- Ответы клиенту ----------

    private static void writeSimple(OutputStream out, int status, String statusText, String contentType, byte[] body) throws IOException {
        String head = "HTTP/1.1 " + status + " " + statusText + "\r\n" +
                "Content-Type: " + contentType + "\r\n" +
                "Content-Length: " + body.length + "\r\n" +
                "Cache-Control: no-store\r\n" +
                "Connection: close\r\n\r\n";
        out.write(head.getBytes(StandardCharsets.ISO_8859_1));
        out.write(body);
        out.flush();
    }

    /** Красивая заглушка вместо ошибки: логотип, пояснение и кнопка «Настройки» по центру. */
    private static void writeFallback(OutputStream out, String title, String subtitle) throws IOException {
        String html = "<!doctype html><html lang='ru'><head><meta charset='utf-8'>"
            + "<meta name='viewport' content='width=device-width,initial-scale=1'>"
            + "<style>html,body{margin:0;height:100%;background:#EDEEF0;font-family:sans-serif;color:#000}"
            + ".wrap{height:100%;display:flex;align-items:center;justify-content:center;padding:24px;box-sizing:border-box}"
            + ".card{background:#fff;border-radius:12px;padding:28px 24px;max-width:340px;width:100%;text-align:center;box-shadow:0 1px 3px rgba(0,0,0,.08)}"
            + ".logo{width:64px;height:64px;border-radius:50%;background:#2688EB;color:#fff;font-size:32px;line-height:64px;margin:0 auto 16px}"
            + "h1{font-size:20px;margin:0 0 8px}p{color:#818C99;font-size:14px;line-height:1.4;margin:0 0 20px}"
            + "button{width:100%;height:44px;border:0;border-radius:8px;background:#2688EB;color:#fff;font-size:15px;font-weight:600}</style></head>"
            + "<body><div class='wrap'><div class='card'><div class='logo'>&#9835;</div><h1>" + title + "</h1><p>" + subtitle + "</p>"
            + "<button onclick='Android.settings()'>Настройки</button></div></div></body></html>";
        writeSimple(out, 200, "OK", "text/html; charset=utf-8", html.getBytes(StandardCharsets.UTF_8));
    }

    private static void writeJsonError(OutputStream out, int status, String msg) throws IOException {
        String j = "{\"error\":\"" + msg.replace("\\", "\\\\").replace("\"", "\\\"") + "\"}";
        writeSimple(out, status, status == 502 ? "Bad Gateway" : "Error", "application/json; charset=utf-8", j.getBytes(StandardCharsets.UTF_8));
    }

    private static String guessMime(String path) {
        String p = path.toLowerCase(Locale.ROOT);
        if (p.endsWith(".mp3")) return "audio/mpeg";
        if (p.endsWith(".flac")) return "audio/flac";
        if (p.endsWith(".m4a") || p.endsWith(".aac")) return "audio/mp4";
        if (p.endsWith(".ogg") || p.endsWith(".opus")) return "audio/ogg";
        if (p.endsWith(".wav")) return "audio/wav";
        if (p.endsWith(".jpg") || p.endsWith(".jpeg")) return "image/jpeg";
        if (p.endsWith(".png")) return "image/png";
        if (p.endsWith(".webp")) return "image/webp";
        if (p.endsWith(".json")) return "application/json; charset=utf-8";
        return "application/octet-stream";
    }

    /** Отдаёт файл с поддержкой Range. */
    private static void serveFile(OutputStream out, File file, String mime, String rangeHeader) throws IOException {
        long total = file.length();
        if (mime == null || mime.isEmpty()) mime = guessMime(file.getName());
        long start = 0, end = total - 1;
        boolean partial = false;
        if (rangeHeader != null && total > 0) {
            String r = rangeHeader.trim();
            if (r.startsWith("bytes=")) {
                String first = r.substring(6).split(",")[0].trim();
                int dash = first.indexOf('-');
                if (dash >= 0) {
                    String a = first.substring(0, dash).trim();
                    String b = first.substring(dash + 1).trim();
                    try {
                        if (a.isEmpty()) {
                            long n = Long.parseLong(b);
                            start = Math.max(0, total - n);
                        } else {
                            start = Long.parseLong(a);
                            if (!b.isEmpty()) end = Math.min(total - 1, Long.parseLong(b));
                        }
                        if (start > end || start >= total) {
                            String head = "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */" + total + "\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                            out.write(head.getBytes(StandardCharsets.ISO_8859_1));
                            out.flush();
                            return;
                        }
                        partial = true;
                    } catch (NumberFormatException ignored) {
                        start = 0; end = total - 1; partial = false;
                    }
                }
            }
        }
        long len = total == 0 ? 0 : end - start + 1;
        StringBuilder sb = new StringBuilder();
        sb.append(partial ? "HTTP/1.1 206 Partial Content\r\n" : "HTTP/1.1 200 OK\r\n");
        sb.append("Content-Type: ").append(mime).append("\r\n");
        sb.append("Accept-Ranges: bytes\r\n");
        sb.append("Content-Length: ").append(len).append("\r\n");
        if (partial) sb.append("Content-Range: bytes ").append(start).append("-").append(end).append("/").append(total).append("\r\n");
        sb.append("Cache-Control: no-store\r\nConnection: close\r\n\r\n");
        out.write(sb.toString().getBytes(StandardCharsets.ISO_8859_1));
        try (RandomAccessFile raf = new RandomAccessFile(file, "r")) {
            raf.seek(start);
            byte[] buf = new byte[32768];
            long left = len;
            while (left > 0) {
                int n = raf.read(buf, 0, (int) Math.min(buf.length, left));
                if (n < 0) break;
                out.write(buf, 0, n);
                left -= n;
            }
        }
        out.flush();
    }

    // ---------- Туннель ----------

    private static final class Resp {
        int status;
        String statusText;
        List<String[]> headers = new ArrayList<>();
        long contentLength = -1;
        BufferedInputStream body;
        Tunnel.Connection conn;

        String header(String lower) {
            for (String[] h : headers) if (h[0].equals(lower)) return h[1];
            return null;
        }

        void close() { if (conn != null) conn.close(); }
    }

    private static String statusText(int code) {
        switch (code) {
            case 200: return "OK";
            case 201: return "Created";
            case 204: return "No Content";
            case 206: return "Partial Content";
            case 304: return "Not Modified";
            case 400: return "Bad Request";
            case 404: return "Not Found";
            case 416: return "Range Not Satisfiable";
            case 500: return "Internal Server Error";
            case 502: return "Bad Gateway";
            default: return "Status";
        }
    }

    /** После первой неудачной попытки 15 секунд не ждём таймаут сервера: сразу отдаём кэш. */
    private volatile long offlineUntil = 0;

    /** Есть ли сейчас связь с сервером (обновляется туннелем и проверкой в /api/status). */
    private volatile boolean online = false;
    /** Была ли связь хотя бы раз с момента запуска прокси. */
    private volatile boolean everOnline = false;
    private final Object probeLock = new Object();
    private volatile long lastProbeAt = 0;
    private static final long PROBE_INTERVAL_MS = 1500;

    private void markOnline() {
        online = true;
        everOnline = true;
        offlineUntil = 0;
    }

    /** Проверка связи с сервером (короткий TLS-туннель без запроса). Не чаще раза в PROBE_INTERVAL_MS. */
    private void maybeProbe(boolean force) {
        synchronized (probeLock) {
            long now = System.currentTimeMillis();
            if (!force && lastProbeAt != 0 && now - lastProbeAt < PROBE_INTERVAL_MS) return;
            lastProbeAt = now;
            Prefs p = new Prefs(ctx);
            if (p.host() == null || p.host().trim().isEmpty()) { online = false; offlineUntil = 0; return; }
            try {
                Tunnel.Connection c = Tunnel.connect(ctx, 1800);
                c.close();
                markOnline();
            } catch (Exception e) {
                online = false;
                offlineUntil = now + 15000;
            }
        }
    }

    /** /api/status: состояние связи и список треков, доступных офлайн из кэша. */
    private void handleStatus(OutputStream out) throws IOException {
        maybeProbe(false);
        String json = "{\"online\":" + online + ",\"ever_online\":" + everOnline + ",\"cached_ids\":" + cache.cachedStreamIdsJson() + "}";
        writeSimple(out, 200, "OK", "application/json; charset=utf-8", json.getBytes(StandardCharsets.UTF_8));
    }

    private Resp tunnelRequest(Request req, boolean stripRange) throws Exception {
        if (System.currentTimeMillis() < offlineUntil) throw new IOException("Сервер недоступен (офлайн)");
        Tunnel.Connection c;
        try {
            c = Tunnel.connect(ctx, 3000);
        } catch (Exception e) {
            online = false;
            offlineUntil = System.currentTimeMillis() + 15000;
            throw e;
        }
        markOnline();
        try {
            StringBuilder sb = new StringBuilder();
            sb.append(req.method).append(' ').append(req.target).append(" HTTP/1.1\r\n");
            sb.append("Host: ").append(new Prefs(ctx).host()).append(':').append(new Prefs(ctx).port()).append("\r\n");
            sb.append("Connection: close\r\n");
            boolean hasLength = false;
            for (String[] h : req.headers) {
                String n = h[0];
                if (n.equals("host") || n.equals("connection") || n.equals("accept-encoding") || n.equals("keep-alive") || n.equals("proxy-connection")) continue;
                if (stripRange && n.equals("range")) continue;
                if (n.equals("content-length")) hasLength = true;
                sb.append(originalHeaderName(h[0])).append(": ").append(h[1]).append("\r\n");
            }
            if (req.body.length > 0 && !hasLength) sb.append("Content-Length: ").append(req.body.length).append("\r\n");
            sb.append("\r\n");
            byte[] headBytes = sb.toString().getBytes(StandardCharsets.ISO_8859_1);
            byte[] all = new byte[headBytes.length + req.body.length];
            System.arraycopy(headBytes, 0, all, 0, headBytes.length);
            System.arraycopy(req.body, 0, all, headBytes.length, req.body.length);
            c.inner.writeFrame(all);

            BufferedInputStream bin = new BufferedInputStream(c.in, 32768);
            Resp r = new Resp();
            r.conn = c;
            String statusLine = readLine(bin);
            if (statusLine == null) throw new IOException("Сервер закрыл соединение без ответа");
            String[] parts = statusLine.split(" ", 3);
            r.status = Integer.parseInt(parts[1].trim());
            r.statusText = parts.length > 2 ? parts[2].trim() : statusText(r.status);
            while (true) {
                String line = readLine(bin);
                if (line == null || line.isEmpty()) break;
                int col = line.indexOf(':');
                if (col <= 0) continue;
                String name = line.substring(0, col).trim().toLowerCase(Locale.ROOT);
                String val = line.substring(col + 1).trim();
                r.headers.add(new String[]{name, val});
                if (name.equals("content-length")) {
                    try { r.contentLength = Long.parseLong(val); } catch (Exception ignored) { }
                }
            }
            r.body = bin;
            return r;
        } catch (Exception e) {
            c.close();
            throw e;
        }
    }

    /** Восстанавливает читаемое имя заголовка из lower-case. */
    private static String originalHeaderName(String lower) {
        switch (lower) {
            case "content-type": return "Content-Type";
            case "content-length": return "Content-Length";
            case "range": return "Range";
            case "user-agent": return "User-Agent";
            case "accept": return "Accept";
            default:
                StringBuilder sb = new StringBuilder();
                boolean up = true;
                for (char c : lower.toCharArray()) {
                    sb.append(up ? Character.toUpperCase(c) : c);
                    up = c == '-';
                }
                return sb.toString();
        }
    }

    private static String readLine(InputStream in) throws IOException {
        ByteArrayOutputStream b = new ByteArrayOutputStream();
        int c;
        while ((c = in.read()) >= 0) {
            if (c == '\n') break;
            if (c != '\r') b.write(c);
            if (b.size() > 65536) throw new IOException("Слишком длинная строка HTTP");
        }
        if (c < 0 && b.size() == 0) return null;
        return new String(b.toByteArray(), StandardCharsets.ISO_8859_1);
    }

    /** Читает тело ответа целиком (по Content-Length или до закрытия соединения). */
    private static byte[] readBody(Resp r, long max) throws IOException {
        ByteArrayOutputStream bos = new ByteArrayOutputStream();
        byte[] buf = new byte[16384];
        if (r.contentLength >= 0) {
            if (r.contentLength > max) throw new IOException("Ответ слишком большой");
            long left = r.contentLength;
            while (left > 0) {
                int n = r.body.read(buf, 0, (int) Math.min(buf.length, left));
                if (n < 0) break;
                bos.write(buf, 0, n);
                left -= n;
            }
        } else {
            int n;
            while ((n = r.body.read(buf)) > 0) {
                bos.write(buf, 0, n);
                if (bos.size() > max) throw new IOException("Ответ слишком большой");
            }
        }
        return bos.toByteArray();
    }

    // ---------- Обработчики ----------

    /** Треки: из кэша, иначе скачиваем целиком в кэш и отдаём. */
    private void handleStream(Socket client, OutputStream out, Request req, String rawId) throws IOException {
        String id;
        try { id = CacheStore.safeId(URLDecoder.decode(rawId, "UTF-8")); }
        catch (Exception e) { id = CacheStore.safeId(rawId); }
        if (id == null) { writeJsonError(out, 404, "Трек не найден"); return; }
        File bin = cache.streamFile(id);
        if (bin.isFile()) {
            serveFile(out, bin, CacheStore.readSmall(cache.streamMime(id)), req.header("range"));
            return;
        }
        // Скачиваем с ПК без Range, сохраняем в кэш.
        Resp r;
        try {
            r = tunnelRequest(req, true);
        } catch (Exception e) {
            Log.w(TAG, "req " + req.method + " " + req.target + ": " + e);
            writeJsonError(out, 502, "Нет связи с сервером");
            return;
        }
        try {
            if (r.status != 200 || r.contentLength <= 0) {
                byte[] body = readBody(r, 4 * 1024 * 1024);
                String head = "HTTP/1.1 " + r.status + " " + statusText(r.status) + "\r\nContent-Type: " +
                        headerOr(r, "content-type", "application/json; charset=utf-8") + "\r\nContent-Length: " + body.length +
                        "\r\nConnection: close\r\n\r\n";
                out.write(head.getBytes(StandardCharsets.ISO_8859_1));
                out.write(body);
                out.flush();
                return;
            }
            String mime = headerOr(r, "content-type", "audio/mpeg");
            String head = "HTTP/1.1 200 OK\r\nContent-Type: " + mime + "\r\nAccept-Ranges: bytes\r\nContent-Length: " +
                    r.contentLength + "\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
            out.write(head.getBytes(StandardCharsets.ISO_8859_1));
            out.flush();

            File tmp = new File(bin.getParentFile(), id + ".bin.tmp");
            boolean clientOk = true;
            try (FileOutputStream fos = new FileOutputStream(tmp)) {
                byte[] buf = new byte[32768];
                long left = r.contentLength;
                while (left > 0) {
                    int n = r.body.read(buf, 0, (int) Math.min(buf.length, left));
                    if (n < 0) throw new IOException("Поток трека оборвался");
                    fos.write(buf, 0, n);
                    left -= n;
                    if (clientOk) {
                        try { out.write(buf, 0, n); out.flush(); }
                        catch (IOException ce) { clientOk = false; }
                    }
                }
            }
            if (bin.exists()) bin.delete();
            if (tmp.renameTo(bin)) {
                CacheStore.writeSmall(cache.streamMime(id), mime);
            } else {
                tmp.delete();
            }
        } catch (Exception e) {
            Log.w(TAG, "stream " + id + ": " + e);
        } finally {
            r.close();
        }
    }

    private static String headerOr(Resp r, String name, String def) {
        String v = r.header(name);
        return v == null || v.isEmpty() ? def : v;
    }

    /** Обложки: кэшируем по id. */
    private void handleCover(Socket client, OutputStream out, Request req, String rawId) throws IOException {
        String id;
        try { id = CacheStore.safeId(URLDecoder.decode(rawId, "UTF-8")); }
        catch (Exception e) { id = CacheStore.safeId(rawId); }
        if (id == null) { writeJsonError(out, 404, "Обложка не найдена"); return; }
        File bin = cache.coverFile(id);
        if (bin.isFile()) {
            serveFile(out, bin, CacheStore.readSmall(cache.coverMime(id)), null);
            return;
        }
        Resp r;
        try {
            r = tunnelRequest(req, false);
        } catch (Exception e) {
            Log.w(TAG, "req " + req.method + " " + req.target + ": " + e);
            writeJsonError(out, 502, "Нет связи с сервером");
            return;
        }
        try {
            byte[] body = readBody(r, 16 * 1024 * 1024);
            if (r.status == 200 && body.length > 0) {
                String mime = headerOr(r, "content-type", "image/jpeg");
                File tmp = new File(bin.getParentFile(), id + ".bin.tmp");
                try (FileOutputStream fos = new FileOutputStream(tmp)) { fos.write(body); }
                if (bin.exists()) bin.delete();
                if (tmp.renameTo(bin)) CacheStore.writeSmall(cache.coverMime(id), mime);
                writeSimple(out, 200, "OK", mime, body);
            } else {
                writeSimple(out, r.status, statusText(r.status), headerOr(r, "content-type", "application/octet-stream"), body);
            }
        } catch (Exception e) {
            Log.w(TAG, "cover " + id + ": " + e);
            writeJsonError(out, 502, "Ошибка загрузки обложки");
        } finally {
            r.close();
        }
    }

    /** /api/library: онлайн — полная библиотека (и обновляем кэш), офлайн — только треки из кэша. */
    private void handleLibrary(OutputStream out, Request req) throws IOException {
        Resp r;
        try {
            r = tunnelRequest(req, true);
        } catch (Exception e) {
            serveOfflineLibrary(out);
            return;
        }
        try {
            byte[] body = readBody(r, 64 * 1024 * 1024);
            if (r.status == 200) saveCacheFile(cache.libraryFile(), body);
            writeSimple(out, r.status, statusText(r.status), headerOr(r, "content-type", "application/json; charset=utf-8"), body);
        } catch (Exception e) {
            serveOfflineLibrary(out);
        } finally {
            r.close();
        }
    }

    /** Офлайн-старт: в сохранённой библиотеке оставляем только треки, которые есть в кэше. */
    private void serveOfflineLibrary(OutputStream out) throws IOException {
        File cf = cache.libraryFile();
        if (!cf.isFile()) { writeJsonError(out, 502, "Нет связи с сервером"); return; }
        byte[] raw = java.nio.file.Files.readAllBytes(cf.toPath());
        byte[] body = filterLibraryToCache(raw);
        writeSimple(out, 200, "OK", "application/json; charset=utf-8", body);
    }

    private byte[] filterLibraryToCache(byte[] raw) {
        try {
            Set<String> cached = cache.cachedStreamIds();
            JSONObject root = new JSONObject(new String(raw, StandardCharsets.UTF_8));
            Set<String> kept = new HashSet<>();
            JSONArray tracks = root.optJSONArray("tracks");
            JSONArray newTracks = new JSONArray();
            if (tracks != null) {
                for (int i = 0; i < tracks.length(); i++) {
                    JSONObject t = tracks.optJSONObject(i);
                    if (t == null) continue;
                    String id = t.optString("id", "");
                    if (cached.contains(id)) { newTracks.put(t); kept.add(id); }
                }
            }
            root.put("tracks", newTracks);
            JSONArray albums = root.optJSONArray("albums");
            if (albums != null) {
                for (int i = 0; i < albums.length(); i++) {
                    JSONObject a = albums.optJSONObject(i);
                    if (a == null) continue;
                    JSONArray items = a.optJSONArray("items");
                    if (items == null) continue;
                    JSONArray ni = new JSONArray();
                    for (int j = 0; j < items.length(); j++) {
                        JSONObject it = items.optJSONObject(j);
                        if (it == null) continue;
                        String tid = it.optString("track_id", "");
                        if (!tid.isEmpty() && kept.contains(tid)) ni.put(it);
                    }
                    a.put("items", ni);
                }
            }
            root.put("offline_filtered", true);
            return root.toString().getBytes(StandardCharsets.UTF_8);
        } catch (Exception e) {
            Log.w(TAG, "filterLibrary: " + e);
            return raw;
        }
    }

    private static void saveCacheFile(File cacheFile, byte[] body) {
        try {
            File tmp = new File(cacheFile.getParentFile(), cacheFile.getName() + ".tmp");
            try (FileOutputStream fos = new FileOutputStream(tmp)) { fos.write(body); }
            if (cacheFile.exists()) cacheFile.delete();
            tmp.renameTo(cacheFile);
        } catch (Exception ignored) { }
    }

    /** /api/version: онлайн — обновляем кэш, офлайн — отдаём кэш. */
    private void handleCachedJson(OutputStream out, Request req, File cacheFile) throws IOException {
        Resp r;
        try {
            r = tunnelRequest(req, true);
        } catch (Exception e) {
            if (cacheFile.isFile()) {
                byte[] body = java.nio.file.Files.readAllBytes(cacheFile.toPath());
                writeSimple(out, 200, "OK", "application/json; charset=utf-8", body);
            } else {
                writeJsonError(out, 502, "Нет связи с сервером");
            }
            return;
        }
        try {
            byte[] body = readBody(r, 64 * 1024 * 1024);
            if (r.status == 200) saveCacheFile(cacheFile, body);
            writeSimple(out, r.status, statusText(r.status), headerOr(r, "content-type", "application/json; charset=utf-8"), body);
        } catch (Exception e) {
            if (cacheFile.isFile()) {
                byte[] body = java.nio.file.Files.readAllBytes(cacheFile.toPath());
                writeSimple(out, 200, "OK", "application/json; charset=utf-8", body);
            } else {
                writeJsonError(out, 502, "Ошибка ответа сервера");
            }
        } finally {
            r.close();
        }
    }

    /** Всё остальное (статика, альбомы, rescan и т.д.) — напрямую через туннель. */
    private void forwardGeneric(OutputStream out, Request req) throws IOException {
        Resp r = null;
        try {
            r = tunnelRequest(req, false);
        } catch (Exception e) {
            Log.w(TAG, "req " + req.method + " " + req.target + ": " + e);
            // Офлайн: отдаём сохранённую копию статики (чтобы интерфейс и кэш треков открывались без сервера).
            if ("GET".equals(req.method)) {
                File cf = cache.staticFile(req.target);
                if (cf != null && cf.isFile()) {
                    byte[] body = java.nio.file.Files.readAllBytes(cf.toPath());
                    writeSimple(out, 200, "OK", CacheStore.staticMime(req.target), body);
                    return;
                }
            }
            if ("GET".equals(req.method) && (req.target.equals("/") || req.target.equals("/index.html"))) {
                writeFallback(out, "Нет связи с сервером", "Проверьте адрес и порт ПК, а также что сервер запущен и доступен по сети.");
                return;
            }
            writeJsonError(out, 502, "Нет связи с сервером");
            return;
        }
        try {
            byte[] body = readBody(r, 128 * 1024 * 1024);
            String contentType = headerOr(r, "content-type", "application/octet-stream");
            if ("GET".equals(req.method) && r.status == 200) {
                File cf = cache.staticFile(req.target);
                if (cf != null) {
                    try {
                        File tmp = new File(cf.getParentFile(), cf.getName() + ".tmp");
                        try (FileOutputStream fos = new FileOutputStream(tmp)) { fos.write(body); }
                        if (cf.exists()) cf.delete();
                        tmp.renameTo(cf);
                    } catch (Exception ignored) { }
                }
            }
            String cacheControl = r.header("cache-control");
            StringBuilder sb = new StringBuilder();
            sb.append("HTTP/1.1 ").append(r.status).append(' ').append(statusText(r.status)).append("\r\n");
            sb.append("Content-Type: ").append(contentType).append("\r\n");
            sb.append("Content-Length: ").append(body.length).append("\r\n");
            if (cacheControl != null) sb.append("Cache-Control: ").append(cacheControl).append("\r\n");
            for (String[] h : r.headers) {
                if (h[0].equals("location")) sb.append("Location: ").append(h[1]).append("\r\n");
            }
            sb.append("Connection: close\r\n\r\n");
            out.write(sb.toString().getBytes(StandardCharsets.ISO_8859_1));
            out.write(body);
            out.flush();
        } catch (Exception e) {
            Log.w(TAG, "forward " + req.target + ": " + e);
        } finally {
            r.close();
        }
    }
}
