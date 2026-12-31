package com.vk.localmusic;

import org.bouncycastle.crypto.engines.GOST3412_2015Engine;
import org.bouncycastle.crypto.modes.EAXBlockCipher;
import org.bouncycastle.crypto.params.AEADParameters;
import org.bouncycastle.crypto.params.KeyParameter;

import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;

import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

/** Внутренний слой: AEAD-кадры Кузнечик-EAX поверх TLS (протокол vkm-inner-v1). */
public final class Crypto {
    public static final int MAX_FRAME = 32 * 1024;
    private static final byte[] MAGIC = "VKM1".getBytes(StandardCharsets.US_ASCII);
    private static final byte[] INFO = "vkm-inner-v1".getBytes(StandardCharsets.US_ASCII);
    private static final SecureRandom RND = new SecureRandom();

    private Crypto() { }

    // ---------- Кодирование ключа ----------

    public static byte[] hexToBytes(String s) {
        s = s.trim();
        if ((s.length() & 1) != 0) throw new IllegalArgumentException("нечётная длина hex");
        byte[] out = new byte[s.length() / 2];
        for (int i = 0; i < out.length; i++) {
            out[i] = (byte) Integer.parseInt(s.substring(i * 2, i * 2 + 2), 16);
        }
        return out;
    }

    public static String toHex(byte[] b) {
        StringBuilder sb = new StringBuilder(b.length * 2);
        for (byte x : b) sb.append(String.format("%02x", x & 0xff));
        return sb.toString();
    }

    /**
     * Разбирает ключ доступа:
     * - 64 hex-символа → 32 байта напрямую (совместимость со старыми ключами);
     * - base64 (обычный или URL-safe), декодирующийся ровно в 32 байта → напрямую;
     * - любой другой непустой текст (ключ, придуманный пользователем, или сгенерированные
     *   60 символов) → SHA-256 от UTF-8 (пробелы по краям отбрасываются).
     * Точно так же ключ разбирает сервер (inner::parse_psk).
     */
    public static byte[] parseKey(String text) {
        if (text == null) return null;
        String t = text.trim();
        if (t.startsWith("\uFEFF")) t = t.substring(1).trim();
        if (t.isEmpty()) return null;
        if (t.matches("(?i)[0-9a-f]{64}")) return hexToBytes(t);
        String compact = t.replaceAll("\\s+", "");
        try {
            byte[] b = Base64.getDecoder().decode(compact);
            if (b.length == 32) return b;
        } catch (Exception ignored) { }
        try {
            byte[] b = Base64.getUrlDecoder().decode(compact);
            if (b.length == 32) return b;
        } catch (Exception ignored) { }
        try {
            return MessageDigest.getInstance("SHA-256").digest(t.getBytes(StandardCharsets.UTF_8));
        } catch (Exception e) {
            return null;
        }
    }

    // ---------- Примитивы ----------

    static byte[] hmac(byte[] key, byte[]... parts) {
        try {
            Mac mac = Mac.getInstance("HmacSHA256");
            mac.init(new SecretKeySpec(key, "HmacSHA256"));
            for (byte[] p : parts) mac.update(p);
            return mac.doFinal();
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    static byte[] hmacSha256(byte[] key, byte[] data) { return hmac(key, data); }

    /** HKDF-SHA256 (extract + expand), один блок вывода до 32 байт. */
    static byte[] hkdf(byte[] salt, byte[] ikm, byte[] info, int len) {
        byte[] prk = hmacSha256(salt, ikm);
        try {
            Mac mac = Mac.getInstance("HmacSHA256");
            mac.init(new SecretKeySpec(prk, "HmacSHA256"));
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] t = new byte[0];
            int counter = 1;
            while (out.size() < len) {
                mac.reset();
                mac.update(t);
                mac.update(info);
                mac.update((byte) counter++);
                t = mac.doFinal();
                out.write(t, 0, t.length);
            }
            byte[] full = out.toByteArray();
            byte[] res = new byte[len];
            System.arraycopy(full, 0, res, 0, len);
            return res;
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    static boolean constantTimeEquals(byte[] a, byte[] b) {
        return MessageDigest.isEqual(a, b);
    }

    static byte[] random(int n) {
        byte[] b = new byte[n];
        RND.nextBytes(b);
        return b;
    }

    // ---------- Соединение ----------

    public static final class InnerConn {
        private final InputStream in;
        private final OutputStream out;
        private byte[] sendKey;
        private byte[] recvKey;
        private long sendSeq = 0;
        private long recvSeq = 0;
        private final byte[] frameBuf = new byte[0];

        public InnerConn(InputStream in, OutputStream out) {
            this.in = in;
            this.out = out;
        }

        public void handshake(byte[] psk) throws IOException {
            byte[] cnonce = random(32);
            byte[] hello = new byte[4 + 32];
            System.arraycopy(MAGIC, 0, hello, 0, 4);
            System.arraycopy(cnonce, 0, hello, 4, 32);
            out.write(hello);
            out.flush();

            byte[] reply = readN(in, 4 + 32 + 32);
            for (int i = 0; i < 4; i++) if (reply[i] != MAGIC[i]) throw new IOException("Неверный ответ сервера");
            byte[] snonce = new byte[32];
            System.arraycopy(reply, 4, snonce, 0, 32);
            byte[] sconfirm = new byte[32];
            System.arraycopy(reply, 36, sconfirm, 0, 32);

            byte[] salt = new byte[64];
            System.arraycopy(cnonce, 0, salt, 0, 32);
            System.arraycopy(snonce, 0, salt, 32, 32);
            byte[] okm = hkdf(salt, psk, INFO, 64);
            byte[] c2s = new byte[32];
            byte[] s2c = new byte[32];
            System.arraycopy(okm, 0, c2s, 0, 32);
            System.arraycopy(okm, 32, s2c, 0, 32);

            byte[] expected = hmac(s2c, new byte[]{'S'}, cnonce, snonce);
            if (!constantTimeEquals(expected, sconfirm)) {
                throw new IOException("Ключ не подходит: сервер не подтвердил владение ключом");
            }
            byte[] cconfirm = hmac(c2s, new byte[]{'C'}, cnonce, snonce);
            out.write(cconfirm);
            out.flush();
            sendKey = c2s;
            recvKey = s2c;
        }

        private static byte[] nonce(long seq) {
            byte[] n = new byte[16];
            for (int i = 0; i < 8; i++) n[i] = (byte) (seq >>> (56 - 8 * i));
            return n;
        }

        private static byte[] aad(long seq) {
            byte[] a = new byte[8];
            for (int i = 0; i < 8; i++) a[i] = (byte) (seq >>> (56 - 8 * i));
            return a;
        }

        private static byte[] seal(byte[] key, long seq, byte[] plain) {
            try {
                EAXBlockCipher cipher = new EAXBlockCipher(new GOST3412_2015Engine());
                cipher.init(true, new AEADParameters(new KeyParameter(key), 128, nonce(seq), aad(seq)));
                byte[] out = new byte[cipher.getOutputSize(plain.length)];
                int len = cipher.processBytes(plain, 0, plain.length, out, 0);
                len += cipher.doFinal(out, len);
                return len == out.length ? out : java.util.Arrays.copyOf(out, len);
            } catch (Exception e) {
                throw new IllegalStateException("ошибка шифрования кадра", e);
            }
        }

        private static byte[] open(byte[] key, long seq, byte[] cipherText) throws IOException {
            try {
                EAXBlockCipher cipher = new EAXBlockCipher(new GOST3412_2015Engine());
                cipher.init(false, new AEADParameters(new KeyParameter(key), 128, nonce(seq), aad(seq)));
                byte[] out = new byte[cipher.getOutputSize(cipherText.length)];
                int len = cipher.processBytes(cipherText, 0, cipherText.length, out, 0);
                len += cipher.doFinal(out, len);
                return len == out.length ? out : java.util.Arrays.copyOf(out, len);
            } catch (Exception e) {
                throw new IOException("Кадр не прошёл проверку подлинности", e);
            }
        }

        public synchronized void writeFrame(byte[] payload) throws IOException {
            int off = 0;
            do {
                int n = Math.min(MAX_FRAME, payload.length - off);
                byte[] pt = new byte[n + 1];
                pt[0] = 1;
                System.arraycopy(payload, off, pt, 1, n);
                byte[] ct = seal(sendKey, sendSeq, pt);
                sendSeq++;
                out.write((ct.length >>> 24) & 0xff);
                out.write((ct.length >>> 16) & 0xff);
                out.write((ct.length >>> 8) & 0xff);
                out.write(ct.length & 0xff);
                out.write(ct);
                off += n;
            } while (off < payload.length);
            out.flush();
        }

        public synchronized byte[] readFrame() throws IOException {
            byte[] hdr = new byte[4];
            int first = in.read();
            if (first < 0) return null;
            hdr[0] = (byte) first;
            readNInto(in, hdr, 1, 3);
            int len = ((hdr[0] & 0xff) << 24) | ((hdr[1] & 0xff) << 16) | ((hdr[2] & 0xff) << 8) | (hdr[3] & 0xff);
            if (len < 17 || len > MAX_FRAME + 17) throw new IOException("Некорректная длина кадра: " + len);
            byte[] ct = readN(in, len);
            byte[] pt = open(recvKey, recvSeq, ct);
            recvSeq++;
            if (pt.length == 0 || pt[0] != 1) throw new IOException("Неизвестный тип кадра");
            byte[] res = new byte[pt.length - 1];
            System.arraycopy(pt, 1, res, 0, res.length);
            return res;
        }
    }

    /** Потоковое чтение из кадров InnerConn. */
    public static final class InnerInputStream extends InputStream {
        private final InnerConn conn;
        private byte[] buf = new byte[0];
        private int pos = 0;
        private boolean eof = false;

        public InnerInputStream(InnerConn conn) { this.conn = conn; }

        @Override
        public int read() throws IOException {
            byte[] one = new byte[1];
            int n = read(one, 0, 1);
            return n < 0 ? -1 : one[0] & 0xff;
        }

        @Override
        public int read(byte[] b, int off, int len) throws IOException {
            if (len == 0) return 0;
            while (pos >= buf.length) {
                if (eof) return -1;
                byte[] f = conn.readFrame();
                if (f == null) { eof = true; return -1; }
                buf = f;
                pos = 0;
            }
            int n = Math.min(len, buf.length - pos);
            System.arraycopy(buf, pos, b, off, n);
            pos += n;
            return n;
        }
    }

    static byte[] readN(InputStream in, int n) throws IOException {
        byte[] b = new byte[n];
        readNInto(in, b, 0, n);
        return b;
    }

    static void readNInto(InputStream in, byte[] b, int off, int len) throws IOException {
        int got = 0;
        while (got < len) {
            int r = in.read(b, off + got, len - got);
            if (r < 0) throw new EOFException("Соединение закрыто");
            got += r;
        }
    }
}
