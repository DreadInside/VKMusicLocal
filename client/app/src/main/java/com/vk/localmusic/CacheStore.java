package com.vk.localmusic;

import android.content.Context;

import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Кэш прослушанных треков, обложек и библиотеки в приватной папке приложения. */
public final class CacheStore {
    private final File root;
    private final File streamDir;
    private final File coverDir;

    public CacheStore(Context ctx) {
        root = new File(ctx.getFilesDir(), "cache");
        streamDir = new File(root, "stream");
        coverDir = new File(root, "covers");
        streamDir.mkdirs();
        coverDir.mkdirs();
    }

    public static String safeId(String id) {
        if (id == null) return null;
        String s = id.replaceAll("[^A-Za-z0-9_-]", "");
        return s.isEmpty() || s.length() > 128 ? null : s;
    }

    public File streamFile(String id) { return new File(streamDir, safeId(id) + ".bin"); }
    public File streamMime(String id) { return new File(streamDir, safeId(id) + ".mime"); }
    public File coverFile(String id) { return new File(coverDir, safeId(id) + ".bin"); }
    public File coverMime(String id) { return new File(coverDir, safeId(id) + ".mime"); }
    /** Статика веб-интерфейса (index.html, js, css, шрифты) для офлайн-запуска. */
    public File staticFile(String target) {
        String path = target;
        int q = path.indexOf('?');
        if (q >= 0) path = path.substring(0, q);
        if (path.equals("/") || path.isEmpty()) path = "/index.html";
        if (!isStaticPath(path)) return null;
        String name = path.replace('/', '_').replaceAll("[^A-Za-z0-9_.-]", "");
        File dir = new File(root, "static");
        dir.mkdirs();
        return new File(dir, name);
    }

    public static boolean isStaticPath(String path) {
        int q = path.indexOf('?');
        if (q >= 0) path = path.substring(0, q);
        return path.equals("/") || path.equals("/index.html") || path.startsWith("/assets/") || path.startsWith("/fonts/");
    }

    public static String staticMime(String path) {
        int q = path.indexOf('?');
        if (q >= 0) path = path.substring(0, q);
        String lower = path.toLowerCase(java.util.Locale.ROOT);
        if (lower.equals("/") || lower.endsWith(".html")) return "text/html; charset=utf-8";
        if (lower.endsWith(".js")) return "application/javascript; charset=utf-8";
        if (lower.endsWith(".css")) return "text/css; charset=utf-8";
        if (lower.endsWith(".svg")) return "image/svg+xml";
        if (lower.endsWith(".woff2")) return "font/woff2";
        if (lower.endsWith(".ttf")) return "font/ttf";
        if (lower.endsWith(".json")) return "application/json; charset=utf-8";
        return "application/octet-stream";
    }

    public File libraryFile() { return new File(root, "library.json"); }
    public File versionFile() { return new File(root, "version.json"); }

    /** Набор id треков, целиком сохранённых в кэш (stream/<id>.bin). */
    public Set<String> cachedStreamIds() {
        Set<String> ids = new HashSet<>();
        File[] fs = streamDir.listFiles();
        if (fs != null) {
            for (File f : fs) {
                String n = f.getName();
                if (f.isFile() && n.endsWith(".bin") && f.length() > 0) ids.add(n.substring(0, n.length() - 4));
            }
        }
        return ids;
    }

    /** Те же id в виде JSON-массива строк (для /api/status). */
    public String cachedStreamIdsJson() {
        List<String> ids = new ArrayList<>(cachedStreamIds());
        Collections.sort(ids);
        StringBuilder sb = new StringBuilder("[");
        for (int i = 0; i < ids.size(); i++) {
            if (i > 0) sb.append(',');
            sb.append('"').append(ids.get(i)).append('"');
        }
        return sb.append(']').toString();
    }

    public static String readSmall(File f) {
        try {
            if (f.isFile() && f.length() < 4096) return Prefs.readText(f).trim();
        } catch (Exception ignored) { }
        return null;
    }

    public static void writeSmall(File f, String text) {
        try {
            File tmp = new File(f.getParentFile(), f.getName() + ".tmp");
            try (OutputStream out = new FileOutputStream(tmp)) {
                out.write(text.getBytes(StandardCharsets.UTF_8));
            }
            if (f.exists()) f.delete();
            tmp.renameTo(f);
        } catch (Exception ignored) { }
    }

    public long totalBytes() {
        long sum = 0;
        sum += sumDir(streamDir);
        sum += sumDir(coverDir);
        File[] top = root.listFiles();
        if (top != null) for (File f : top) if (f.isFile()) sum += f.length();
        return sum;
    }

    private static long sumDir(File d) {
        long s = 0;
        File[] fs = d.listFiles();
        if (fs != null) for (File f : fs) if (f.isFile()) s += f.length();
        return s;
    }

    /** Удаляет кэш треков и обложек; библиотека остаётся, чтобы список не пропал. */
    public void clearTracks() {
        clearDir(streamDir);
        clearDir(coverDir);
    }

    private static void clearDir(File d) {
        File[] fs = d.listFiles();
        if (fs != null) for (File f : fs) if (f.isFile()) f.delete();
    }

    public static String humanSize(long bytes) {
        if (bytes < 1024) return bytes + " Б";
        double kb = bytes / 1024.0;
        if (kb < 1024) return String.format("%.1f КБ", kb);
        double mb = kb / 1024.0;
        if (mb < 1024) return String.format("%.1f МБ", mb);
        return String.format("%.2f ГБ", mb / 1024.0);
    }
}
