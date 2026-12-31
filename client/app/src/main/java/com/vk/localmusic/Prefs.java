package com.vk.localmusic;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.Uri;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Настройки клиента и приватные файлы (ключ Кузнечика, сертификаты mTLS). */
public final class Prefs {
    /** Встроенный ключ внутреннего слоя (hex, 32 байта). Меняется через настройки. */
    public static final String DEFAULT_PSK_HEX = "5bu8mnYpStx2m5Sx63PQSKIqFKIDYIRfRc4AvW21M8YNFoAuNV0oMQsspJWP";

    public static final String CA_FILE = "ca.crt";
    public static final String CLIENT_CERT_FILE = "client.crt";
    public static final String CLIENT_KEY_FILE = "client.key";
    public static final String INNER_KEY_FILE = "inner.key";

    private final Context ctx;
    private final SharedPreferences sp;

    public Prefs(Context ctx) {
        this.ctx = ctx.getApplicationContext();
        this.sp = this.ctx.getSharedPreferences("vkml", Context.MODE_PRIVATE);
    }

    public String host() { return sp.getString("host", "").trim(); }
    public int port() { return sp.getInt("port", 8443); }
    /** Локальный HTTP-порт сервера для браузера (config.toml → port), по умолчанию 8080. */
    public int localPort() { return sp.getInt("local_port", 8080); }
    /** Адрес страницы в браузере на ПК: буквенный vk.localhost и локальный порт сервера. */
    public String browserUrl() { return "http://vk.localhost:" + localPort() + "/"; }

    public void saveServer(String host, int port) {
        sp.edit().putString("host", host == null ? "" : host.trim()).putInt("port", port).apply();
    }

    public void saveLocalPort(int localPort) {
        sp.edit().putInt("local_port", localPort).apply();
    }

    public File privateFile(String name) { return new File(ctx.getFilesDir(), name); }

    /** Ключ Кузнечика: загруженный из файла или встроенный. */
    public byte[] psk() {
        File f = privateFile(INNER_KEY_FILE);
        if (f.isFile()) {
            try {
                byte[] k = Crypto.parseKey(readText(f));
                if (k != null) return k;
            } catch (Exception ignored) { }
        }
        try {
            return Crypto.parseKey(DEFAULT_PSK_HEX);
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public boolean hasCustomKey() { return privateFile(INNER_KEY_FILE).isFile(); }

    public boolean hasCustomAccess() { return hasCustomKey() || hasCustomCerts(); }

    /** Импорт ключа из файла: сохраняется исходный текст (ключ — любой непустой текст). */
    public void importKey(byte[] text) throws Exception {
        String t = new String(text, StandardCharsets.UTF_8);
        if (t.startsWith("\uFEFF")) t = t.substring(1);
        setKeyText(t);
    }

    /** Сохранить текстовый ключ доступа (любой непустой текст; пробелы по краям отбрасываются). */
    public void setKeyText(String text) {
        String t = text == null ? "" : text.trim();
        if (Crypto.parseKey(t) == null) throw new IllegalArgumentException("Ключ не может быть пустым");
        try {
            write(privateFile(INNER_KEY_FILE), t.getBytes(StandardCharsets.UTF_8));
        } catch (Exception e) {
            throw new IllegalStateException("Не удалось сохранить ключ: " + e.getMessage());
        }
    }

    /** Сохранённый пользователем текстовый ключ или null, если используется встроенный. */
    public String customKeyText() {
        File f = privateFile(INNER_KEY_FILE);
        if (!f.isFile()) return null;
        try {
            String t = readText(f).trim();
            if (t.startsWith("\uFEFF")) t = t.substring(1).trim();
            return Crypto.parseKey(t) == null ? null : t;
        } catch (Exception e) {
            return null;
        }
    }

    /** Действующий ключ доступа текстом: сохранённый пользователем или встроенный. */
    public String effectiveKeyText() {
        String t = customKeyText();
        return t != null ? t : DEFAULT_PSK_HEX;
    }

    public void resetKey() { privateFile(INNER_KEY_FILE).delete(); }

    public void resetCerts() {
        privateFile(CA_FILE).delete();
        privateFile(CLIENT_CERT_FILE).delete();
        privateFile(CLIENT_KEY_FILE).delete();
    }

    public void resetAllAccess() {
        resetKey();
        resetCerts();
    }

    /**
     * Импорт единого файла доступа (client-bundle.txt): ключ Кузнечика, CA, клиентский сертификат
     * и приватный ключ клиента. Форматы PEM и hex-ключ распознаются по содержимому.
     */
    public void importBundle(byte[] data) throws Exception {
        String text = new String(data, StandardCharsets.UTF_8);
        if (text.startsWith("\uFEFF")) text = text.substring(1);
        List<String> certs = new ArrayList<>();
        String clientKey = null;
        String innerKey = null;
        Matcher pem = Pattern.compile("-----BEGIN [A-Z0-9 ]+-----\\s*[\\s\\S]*?-----END [A-Z0-9 ]+-----").matcher(text);
        while (pem.find()) {
            String block = pem.group().trim() + "\n";
            if (block.contains("BEGIN CERTIFICATE")) certs.add(block);
            else if (block.contains("PRIVATE KEY")) {
                if (clientKey == null) clientKey = block;
            }
        }
        // Ключ — первая непустая строка вне PEM-блоков, не начинающаяся с «#» (любой текст).
        String outsidePem = pem.replaceAll("");
        for (String line : outsidePem.split("\\r?\\n")) {
            String t = line.trim();
            if (t.startsWith("\uFEFF")) t = t.substring(1).trim();
            if (t.isEmpty() || t.startsWith("#")) continue;
            innerKey = t;
            break;
        }
        if (innerKey == null || certs.size() < 2 || clientKey == null) {
            StringBuilder miss = new StringBuilder();
            if (innerKey == null) miss.append("ключ доступа; ");
            if (certs.size() < 2) miss.append("CA и сертификат клиента; ");
            if (clientKey == null) miss.append("ключ клиента; ");
            throw new IllegalArgumentException("В файле не хватает: " + miss + "нужен единый файл доступа клиента");
        }
        write(privateFile(INNER_KEY_FILE), innerKey.getBytes(StandardCharsets.UTF_8));
        writePrivateText(CA_FILE, certs.get(0));
        writePrivateText(CLIENT_CERT_FILE, certs.get(1));
        writePrivateText(CLIENT_KEY_FILE, clientKey);
    }

    private void writePrivateText(String name, String content) throws Exception {
        File tmp = new File(ctx.getFilesDir(), name + ".tmp");
        write(tmp, content.getBytes(StandardCharsets.UTF_8));
        File dst = privateFile(name);
        if (dst.exists()) dst.delete();
        if (!tmp.renameTo(dst)) throw new IllegalStateException("Не удалось сохранить " + name);
    }

    /** Сертификат/ключ/CA: из приватной папки, иначе из встроенных assets. */
    public File certFile(String name) throws Exception {
        File f = privateFile(name);
        if (f.isFile() && f.length() > 0) return f;
        // Извлекаем встроенный файл во временный приватный файл.
        File def = new File(ctx.getCacheDir(), "def_" + name);
        if (!def.isFile() || def.length() == 0) {
            ensureDefaults(ctx);
        }
        return def;
    }

    /** При старте приложения (до запуска прокси) извлекает встроенные сертификаты из assets.
     *  Если APK обновился (новый lastUpdateTime), файлы в кэше перезаписываются — иначе после
     *  установки поверх старой версии оставались бы прежние встроенные ключи и сертификаты. */
    public static synchronized void ensureDefaults(Context ctx) {
        Context app = ctx.getApplicationContext();
        long stamp = 0;
        try {
            stamp = app.getPackageManager().getPackageInfo(app.getPackageName(), 0).lastUpdateTime;
        } catch (Exception ignored) { }
        SharedPreferences sp = app.getSharedPreferences("vkml_defaults", Context.MODE_PRIVATE);
        boolean fresh = sp.getLong("stamp", -1) == stamp;
        for (String name : new String[]{CA_FILE, CLIENT_CERT_FILE, CLIENT_KEY_FILE}) {
            File def = new File(app.getCacheDir(), "def_" + name);
            if (fresh && def.isFile() && def.length() > 0) continue;
            try (InputStream in = app.getAssets().open("certs/" + name);
                 java.io.ByteArrayOutputStream bos = new java.io.ByteArrayOutputStream()) {
                copy(in, bos);
                byte[] data = bos.toByteArray();
                try (OutputStream out = new FileOutputStream(def)) { out.write(data); }
            } catch (Exception ignored) { }
        }
        sp.edit().putLong("stamp", stamp).apply();
    }

    public boolean hasCustomCerts() {
        return privateFile(CA_FILE).isFile() && privateFile(CLIENT_CERT_FILE).isFile() && privateFile(CLIENT_KEY_FILE).isFile();
    }

    /** Копирует выбранный пользователем файл в приватное хранилище под именем name. */
    public void importFile(Uri uri, String name) throws Exception {
        try (InputStream in = ctx.getContentResolver().openInputStream(uri)) {
            if (in == null) throw new IllegalArgumentException("Не удалось открыть файл");
            File tmp = new File(ctx.getFilesDir(), name + ".tmp");
            try (OutputStream out = new FileOutputStream(tmp)) { copy(in, out); }
            File dst = privateFile(name);
            if (dst.exists()) dst.delete();
            if (!tmp.renameTo(dst)) throw new IllegalStateException("Не удалось сохранить файл");
        }
    }

    public static String readText(File f) throws Exception {
        try (InputStream in = new java.io.FileInputStream(f)) {
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            copy(in, bos);
            return new String(bos.toByteArray(), StandardCharsets.UTF_8);
        }
    }

    private static void write(File f, byte[] data) throws Exception {
        try (OutputStream out = new FileOutputStream(f)) { out.write(data); }
    }

    private static void copy(InputStream in, OutputStream out) throws Exception {
        byte[] buf = new byte[16384];
        int n;
        while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
    }
}
