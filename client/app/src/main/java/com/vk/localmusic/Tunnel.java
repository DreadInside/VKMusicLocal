package com.vk.localmusic;

import android.content.Context;

import java.io.ByteArrayInputStream;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.security.KeyFactory;
import java.security.PrivateKey;
import java.security.Signature;
import java.security.cert.CertificateFactory;
import java.security.cert.X509Certificate;
import java.security.spec.PKCS8EncodedKeySpec;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;

import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.TrustManager;
import javax.net.ssl.X509ExtendedKeyManager;
import javax.net.ssl.X509TrustManager;

/** Подключение к ПК: TLS 1.3 + mTLS, затем внутреннее рукопожатие Кузнечика. */
public final class Tunnel {
    private Tunnel() { }

    public static final class Connection implements AutoCloseable {
        public final SSLSocket socket;
        public final Crypto.InnerConn inner;
        public final Crypto.InnerInputStream in;

        Connection(SSLSocket socket, Crypto.InnerConn inner) {
            this.socket = socket;
            this.inner = inner;
            this.in = new Crypto.InnerInputStream(inner);
        }

        @Override
        public void close() {
            try { socket.close(); } catch (Exception ignored) { }
        }
    }

    /** Полное подключение с таймаутом (мс). */
    public static Connection connect(Context ctx, int timeoutMs) throws Exception {
        Prefs p = new Prefs(ctx);
        String host = p.host();
        if (host.isEmpty()) throw new IllegalStateException("Не указан адрес сервера (откройте настройки)");
        int port = p.port();
        if (port <= 0 || port > 65535) throw new IllegalStateException("Некорректный порт");
        byte[] psk = p.psk();

        X509Certificate ca = loadCert(Prefs.readText(p.certFile(Prefs.CA_FILE)));
        X509Certificate clientCert = loadCert(Prefs.readText(p.certFile(Prefs.CLIENT_CERT_FILE)));
        PrivateKey clientKey = loadKey(Prefs.readText(p.certFile(Prefs.CLIENT_KEY_FILE)));

        SSLContext ssl = SSLContext.getInstance("TLS");
        ssl.init(new javax.net.ssl.KeyManager[]{new ClientKeyManager(clientCert, clientKey)},
                new TrustManager[]{new PinnedTrustManager(ca, host)}, null);
        SSLSocket sock = (SSLSocket) ssl.getSocketFactory().createSocket();
        sock.connect(new InetSocketAddress(host, port), timeoutMs);
        sock.setSoTimeout(timeoutMs);
        try {
            sock.setEnabledProtocols(new String[]{"TLSv1.3", "TLSv1.2"});
        } catch (Exception ignored) { }
        sock.startHandshake();

        Crypto.InnerConn inner = new Crypto.InnerConn(sock.getInputStream(), sock.getOutputStream());
        inner.handshake(psk);
        sock.setSoTimeout(30000);
        return new Connection(sock, inner);
    }

    /** Быстрая проверка: только TLS + mTLS. */
    public static String checkTls(Context ctx) {
        try {
            Prefs p = new Prefs(ctx);
            String host = p.host();
            if (host.isEmpty()) return "Не указан адрес сервера";
            int port = p.port();
            X509Certificate ca = loadCert(Prefs.readText(p.certFile(Prefs.CA_FILE)));
            X509Certificate clientCert = loadCert(Prefs.readText(p.certFile(Prefs.CLIENT_CERT_FILE)));
            PrivateKey clientKey = loadKey(Prefs.readText(p.certFile(Prefs.CLIENT_KEY_FILE)));
            SSLContext ssl = SSLContext.getInstance("TLS");
            ssl.init(new javax.net.ssl.KeyManager[]{new ClientKeyManager(clientCert, clientKey)},
                    new TrustManager[]{new PinnedTrustManager(ca, host)}, null);
            try (SSLSocket sock = (SSLSocket) ssl.getSocketFactory().createSocket()) {
                sock.connect(new InetSocketAddress(host, port), 6000);
                sock.setSoTimeout(6000);
                sock.startHandshake();
                return "TLS + mTLS: соединение принято сервером";
            }
        } catch (Exception e) {
            return "Ошибка TLS: " + describe(e);
        }
    }

    /** Полная проверка: TLS + mTLS + ключ Кузнечика. */
    public static String checkFull(Context ctx) {
        try (Connection c = connect(ctx, 6000)) {
            return "OK: сервер принял сертификат и ключ";
        } catch (Exception e) {
            return "Ошибка: " + describe(e);
        }
    }

    private static String describe(Exception e) {
        String m = e.getMessage();
        if (m == null || m.isEmpty()) m = e.getClass().getSimpleName();
        return m;
    }

    private static X509Certificate loadCert(String pem) throws Exception {
        byte[] der = pemToDer(pem);
        return (X509Certificate) CertificateFactory.getInstance("X.509").generateCertificate(new ByteArrayInputStream(der));
    }

    private static PrivateKey loadKey(String pem) throws Exception {
        byte[] der = pemToDer(pem);
        return KeyFactory.getInstance("EC").generatePrivate(new PKCS8EncodedKeySpec(der));
    }

    private static byte[] pemToDer(String pem) {
        StringBuilder sb = new StringBuilder();
        for (String line : pem.split("\\r?\\n")) {
            if (line.startsWith("-----")) continue;
            sb.append(line.trim());
        }
        return Base64.getDecoder().decode(sb.toString());
    }

    private static final class ClientKeyManager extends X509ExtendedKeyManager {
        private final X509Certificate cert;
        private final PrivateKey key;
        private static final String ALIAS = "vkml-client";

        ClientKeyManager(X509Certificate cert, PrivateKey key) {
            this.cert = cert;
            this.key = key;
        }

        @Override public String[] getClientAliases(String s, java.security.Principal[] p) { return new String[]{ALIAS}; }
        @Override public String chooseClientAlias(String[] s, java.security.Principal[] p, java.net.Socket sock) { return ALIAS; }
        @Override public String[] getServerAliases(String s, java.security.Principal[] p) { return null; }
        @Override public String chooseServerAlias(String s, java.security.Principal[] p, java.net.Socket sock) { return null; }
        @Override public X509Certificate[] getCertificateChain(String alias) { return new X509Certificate[]{cert}; }
        @Override public PrivateKey getPrivateKey(String alias) { return key; }
    }

    private static final class PinnedTrustManager implements X509TrustManager {
        private final X509Certificate ca;
        private final String host;

        PinnedTrustManager(X509Certificate ca, String host) {
            this.ca = ca;
            this.host = host;
        }

        @Override public void checkClientTrusted(X509Certificate[] chain, String authType) {
            throw new UnsupportedOperationException();
        }

        @Override
        public void checkServerTrusted(X509Certificate[] chain, String authType) throws java.security.cert.CertificateException {
            try {
                if (chain == null || chain.length == 0) throw new java.security.cert.CertificateException("Нет сертификата сервера");
                X509Certificate leaf = chain[0];
                leaf.checkValidity();
                // Подпись листового сертификата нашим CA.
                Signature sig = Signature.getInstance(leaf.getSigAlgName());
                sig.initVerify(ca.getPublicKey());
                sig.update(leaf.getTBSCertificate());
                // Сертификат вшит в сервер: доверяем только подписи нашим CA, IP/имя в SAN не проверяем.
                if (!sig.verify(leaf.getSignature())) throw new java.security.cert.CertificateException("Сертификат сервера подписан не нашим CA");
            } catch (java.security.cert.CertificateException e) {
                throw e;
            } catch (Exception e) {
                throw new java.security.cert.CertificateException("Проверка сертификата сервера: " + e.getMessage());
            }
        }

        @Override public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[]{ca}; }
    }
}
