//! Внутренний шифрованный слой поверх TLS: кадры, зашифрованные Кузнечиком (ГОСТ Р 34.12-2015)
//! в режиме EAX (AEAD), ключи сессии выводятся через HKDF-SHA256 из общего ключа (PSK).
//!
//! Протокол:
//! 1. Клиент → сервер: `VKM1` + cnonce[32].
//! 2. Сервер → клиент: `VKM1` + snonce[32] + sconfirm[32].
//! 3. Клиент → сервер: cconfirm[32].
//! 4. Далее — кадры: u32 BE (длина ciphertext+tag), ciphertext, tag[16].
//!    Nonce = seq(u64 BE) || 0[8], AAD = seq(u64 BE), plaintext = type(1=data) || payload.
//!    Для каждого направления свой ключ и свой счётчик seq (с нуля).

use std::io;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const MAGIC: &[u8; 4] = b"VKM1";
pub const NONCE_LEN: usize = 32;
pub const KEY_LEN: usize = 32;
pub const MAX_FRAME: usize = 128 * 1024;
const HKDF_INFO: &[u8] = b"vkm-inner-v1";

pub type Psk = [u8; KEY_LEN];

fn err(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

struct HkdfLen(usize);
impl ring::hkdf::KeyType for HkdfLen {
    fn len(&self) -> usize {
        self.0
    }
}

#[derive(Clone)]
pub struct SessionKeys {
    pub c2s: [u8; KEY_LEN],
    pub s2c: [u8; KEY_LEN],
    pub cconfirm: [u8; KEY_LEN],
    pub sconfirm: [u8; KEY_LEN],
}

fn hmac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut ctx = ring::hmac::Context::with_key(&ring::hmac::Key::new(ring::hmac::HMAC_SHA256, key));
    for p in parts {
        ctx.update(p);
    }
    let tag = ctx.sign();
    let mut out = [0u8; 32];
    out.copy_from_slice(tag.as_ref());
    out
}

fn verify_confirm(key: &[u8; KEY_LEN], label: &[u8], cnonce: &[u8; NONCE_LEN], snonce: &[u8; NONCE_LEN], got: &[u8]) -> Result<(), ()> {
    let k = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, key);
    let mut msg = Vec::with_capacity(1 + cnonce.len() + snonce.len());
    msg.extend_from_slice(label);
    msg.extend_from_slice(cnonce);
    msg.extend_from_slice(snonce);
    ring::hmac::verify(&k, &msg, got).map_err(|_| ())
}

pub fn derive_keys(psk: &Psk, cnonce: &[u8; NONCE_LEN], snonce: &[u8; NONCE_LEN]) -> SessionKeys {
    let mut salt_bytes = Vec::with_capacity(64);
    salt_bytes.extend_from_slice(cnonce);
    salt_bytes.extend_from_slice(snonce);
    let salt = ring::hkdf::Salt::new(ring::hkdf::HKDF_SHA256, &salt_bytes);
    let prk = salt.extract(psk);
    let okm = prk.expand(&[HKDF_INFO], HkdfLen(64)).expect("hkdf expand");
    let mut out = [0u8; 64];
    okm.fill(&mut out).expect("hkdf fill");
    let mut c2s = [0u8; 32];
    let mut s2c = [0u8; 32];
    c2s.copy_from_slice(&out[..32]);
    s2c.copy_from_slice(&out[32..]);
    let cconfirm = hmac(&c2s, &[b"C", cnonce, snonce]);
    let sconfirm = hmac(&s2c, &[b"S", cnonce, snonce]);
    SessionKeys { c2s, s2c, cconfirm, sconfirm }
}

pub fn random_nonce() -> [u8; NONCE_LEN] {
    use ring::rand::{SecureRandom, SystemRandom};
    let mut n = [0u8; NONCE_LEN];
    SystemRandom::new().fill(&mut n).expect("rng");
    n
}

fn seal(key: &[u8; KEY_LEN], seq: u64, plaintext: &[u8]) -> Result<Vec<u8>, io::Error> {
    use aead::{Aead, KeyInit, Payload};
    use eax::Eax;
    let cipher = Eax::<kuznyechik::Kuznyechik>::new_from_slice(key).map_err(|_| err("ключ"))?;
    let mut nonce_bytes = [0u8; 16];
    nonce_bytes[..8].copy_from_slice(&seq.to_be_bytes());
    let aad = seq.to_be_bytes();
    cipher
        .encrypt((&nonce_bytes).into(), Payload { msg: plaintext, aad: &aad })
        .map_err(|_| err("ошибка шифрования кадра"))
}

fn open(key: &[u8; KEY_LEN], seq: u64, ciphertext: &[u8]) -> Result<Vec<u8>, io::Error> {
    use aead::{Aead, KeyInit, Payload};
    use eax::Eax;
    let cipher = Eax::<kuznyechik::Kuznyechik>::new_from_slice(key).map_err(|_| err("ключ"))?;
    let mut nonce_bytes = [0u8; 16];
    nonce_bytes[..8].copy_from_slice(&seq.to_be_bytes());
    let aad = seq.to_be_bytes();
    cipher
        .decrypt((&nonce_bytes).into(), Payload { msg: ciphertext, aad: &aad })
        .map_err(|_| err("кадр не прошёл проверку подлинности"))
}

pub struct FrameReader<R> {
    inner: R,
    key: [u8; KEY_LEN],
    seq: u64,
}

pub struct FrameWriter<W> {
    inner: W,
    key: [u8; KEY_LEN],
    seq: u64,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(inner: R, key: [u8; KEY_LEN]) -> Self {
        Self { inner, key, seq: 0 }
    }

    /// Читает один кадр. `Ok(None)` — чистый EOF до начала кадра.
    pub async fn read_frame(&mut self) -> io::Result<Option<Vec<u8>>> {
        let mut len_buf = [0u8; 4];
        match self.inner.read_exact(&mut len_buf).await {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e),
        }
        let len = u32::from_be_bytes(len_buf) as usize;
        if len < 17 || len > MAX_FRAME + 17 {
            return Err(err("некорректная длина кадра"));
        }
        let mut buf = vec![0u8; len];
        self.inner.read_exact(&mut buf).await?;
        let pt = open(&self.key, self.seq, &buf)?;
        self.seq = self.seq.checked_add(1).ok_or_else(|| err("переполнение счётчика кадров"))?;
        if pt.is_empty() || pt[0] != 1 {
            return Err(err("неизвестный тип кадра"));
        }
        Ok(Some(pt[1..].to_vec()))
    }
}

impl<W: AsyncWrite + Unpin> FrameWriter<W> {
    pub fn new(inner: W, key: [u8; KEY_LEN]) -> Self {
        Self { inner, key, seq: 0 }
    }

    pub async fn write_frame(&mut self, payload: &[u8]) -> io::Result<()> {
        // Слишком большой кусок разбиваем на несколько кадров.
        if payload.is_empty() {
            return self.write_one(&[]).await;
        }
        for chunk in payload.chunks(MAX_FRAME) {
            self.write_one(chunk).await?;
        }
        Ok(())
    }

    async fn write_one(&mut self, payload: &[u8]) -> io::Result<()> {
        let mut pt = Vec::with_capacity(payload.len() + 1);
        pt.push(1u8);
        pt.extend_from_slice(payload);
        let ct = seal(&self.key, self.seq, &pt)?;
        self.seq = self.seq.checked_add(1).ok_or_else(|| err("переполнение счётчика кадров"))?;
        self.inner.write_all(&(ct.len() as u32).to_be_bytes()).await?;
        self.inner.write_all(&ct).await?;
        self.inner.flush().await?;
        Ok(())
    }
}

async fn read_exact_io<S: AsyncRead + Unpin>(s: &mut S, buf: &mut [u8]) -> io::Result<()> {
    s.read_exact(buf).await.map(|_| ())
}

async fn write_all_io<S: AsyncWrite + Unpin>(s: &mut S, buf: &[u8]) -> io::Result<()> {
    s.write_all(buf).await?;
    s.flush().await
}

/// Серверная часть рукопожатия. При неверном PSK/подтверждении возвращает ошибку.
pub async fn server_handshake<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, psk: &Psk) -> io::Result<SessionKeys> {
    let mut hello = [0u8; 4 + NONCE_LEN];
    read_exact_io(stream, &mut hello).await?;
    if &hello[..4] != MAGIC {
        return Err(err("неверный заголовок внутреннего протокола"));
    }
    let mut cnonce = [0u8; NONCE_LEN];
    cnonce.copy_from_slice(&hello[4..]);
    let snonce = random_nonce();
    let keys = derive_keys(psk, &cnonce, &snonce);
    let mut reply = Vec::with_capacity(4 + NONCE_LEN + 32);
    reply.extend_from_slice(MAGIC);
    reply.extend_from_slice(&snonce);
    reply.extend_from_slice(&keys.sconfirm);
    write_all_io(stream, &reply).await?;
    let mut cconfirm = [0u8; 32];
    read_exact_io(stream, &mut cconfirm).await?;
    verify_confirm(&keys.c2s, b"C", &cnonce, &snonce, &cconfirm)
        .map_err(|_| err("клиент не подтвердил владение ключом"))?;
    Ok(keys)
}

/// Клиентская часть рукопожатия (используется в тестах и CLI-проверке).
pub async fn client_handshake<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, psk: &Psk) -> io::Result<SessionKeys> {
    let cnonce = random_nonce();
    let mut hello = Vec::with_capacity(4 + NONCE_LEN);
    hello.extend_from_slice(MAGIC);
    hello.extend_from_slice(&cnonce);
    write_all_io(stream, &hello).await?;
    let mut reply = [0u8; 4 + NONCE_LEN + 32];
    read_exact_io(stream, &mut reply).await?;
    if &reply[..4] != MAGIC {
        return Err(err("неверный ответ сервера"));
    }
    let mut snonce = [0u8; NONCE_LEN];
    snonce.copy_from_slice(&reply[4..4 + NONCE_LEN]);
    let mut sconfirm = [0u8; 32];
    sconfirm.copy_from_slice(&reply[4 + NONCE_LEN..]);
    let keys = derive_keys(psk, &cnonce, &snonce);
    verify_confirm(&keys.s2c, b"S", &cnonce, &snonce, &sconfirm)
        .map_err(|_| err("сервер не подтвердил владение ключом"))?;
    write_all_io(stream, &keys.cconfirm).await?;
    Ok(keys)
}

/// Разбор ключа внутреннего слоя из текста:
/// - 64 hex-символа → 32 байта напрямую (совместимость со старыми ключами);
/// - base64 (обычный или URL-safe), декодирующийся ровно в 32 байта → напрямую;
/// - любой другой непустой текст (ключ, придуманный пользователем, или сгенерированные
///   60 символов) → SHA-256 от UTF-8 (пробелы по краям отбрасываются).
/// Точно так же ключ разбирает Android-клиент (`Crypto.parseKey`).
pub fn parse_psk(text: &str) -> Result<Psk, String> {
    let t = text.trim_matches(|c: char| c.is_ascii_whitespace());
    if t.is_empty() {
        return Err("Ключ пуст".into());
    }
    if t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit()) {
        let mut out = [0u8; KEY_LEN];
        for i in 0..KEY_LEN {
            out[i] = u8::from_str_radix(&t[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?;
        }
        return Ok(out);
    }
    use base64::Engine;
    let compact: String = t.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    for engine in [&base64::engine::general_purpose::STANDARD, &base64::engine::general_purpose::URL_SAFE] {
        if let Ok(bytes) = engine.decode(&compact) {
            if bytes.len() == KEY_LEN {
                let mut out = [0u8; KEY_LEN];
                out.copy_from_slice(&bytes);
                return Ok(out);
            }
        }
    }
    let d = ring::digest::digest(&ring::digest::SHA256, t.as_bytes());
    let mut out = [0u8; KEY_LEN];
    out.copy_from_slice(d.as_ref());
    Ok(out)
}

/// Генерирует текстовый ключ доступа: 60 символов из однозначного алфавита
/// (латинские буквы и цифры без 0/O/1/l/I — их легко перепутать при вводе вручную).
pub fn generate_key_text() -> String {
    use ring::rand::SecureRandom;
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    const LEN: usize = 60;
    let n = ALPHABET.len();
    let limit = 256 - (256 % n);
    let rng = ring::rand::SystemRandom::new();
    let mut out = String::with_capacity(LEN);
    let mut buf = [0u8; 64];
    while out.len() < LEN {
        rng.fill(&mut buf).expect("rng");
        for b in buf {
            if (b as usize) < limit {
                out.push(ALPHABET[(b as usize) % n] as char);
                if out.len() == LEN {
                    break;
                }
            }
        }
    }
    out
}

pub fn psk_to_hex(psk: &Psk) -> String {
    psk.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    /// Вектор совместимости с Android-клиентом (BouncyCastle Kuznyechik+EAX из Crypto.java).
    #[test]
    fn interop_vector_bc() {
        // Фиксированный тестовый ключ (не боевой) — вектор не ломается при перевыпуске ключей tools/gen-keys.sh.
        let psk = parse_psk("00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff").unwrap();
        let ct = seal(&psk, 0, b"hello-kuznyechik").unwrap();
        let hex: String = ct.iter().map(|b| format!("{b:02x}")).collect();
        // Посчитано Crypto.java (BouncyCastle GOST3412_2015 + EAX): nonce = 16 байт (seq=0), AAD = 8 байт (seq=0).
        assert_eq!(hex, "aaa49397cea72c61a87d3611be8edf0ae2a7a23feb0ac8059c484d2391821b55");
    }

    use super::*;

    #[test]
    fn roundtrip_and_tamper() {
        let psk = [7u8; 32];
        let cnonce = [1u8; 32];
        let snonce = [2u8; 32];
        let k = derive_keys(&psk, &cnonce, &snonce);
        let ct = seal(&k.c2s, 5, b"\x01hello").unwrap();
        let pt = open(&k.c2s, 5, &ct).unwrap();
        assert_eq!(pt, b"\x01hello");
        assert!(open(&k.s2c, 5, &ct).is_err());
        assert!(open(&k.c2s, 6, &ct).is_err());
        let mut bad = ct.clone();
        bad[0] ^= 0x80;
        assert!(open(&k.c2s, 5, &bad).is_err());
    }

    #[tokio::test]
    async fn handshake_and_frames() {
        let psk = [9u8; 32];
        let (a, b) = tokio::io::duplex(4096);
        let mut client = a;
        let mut server = b;
        let (cr, cw) = tokio::join!(
            async {
                let keys = client_handshake(&mut client, &psk).await.unwrap();
                (client, keys)
            },
            async {
                let keys = server_handshake(&mut server, &psk).await.unwrap();
                (server, keys)
            }
        );
        let (mut cstream, ck) = cr;
        let (mut sstream, sk) = cw;
        let mut cw = FrameWriter::new(&mut cstream, ck.c2s);
        let mut sr = FrameReader::new(&mut sstream, sk.c2s);
        cw.write_frame(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();
        let f = sr.read_frame().await.unwrap().unwrap();
        assert_eq!(f, b"GET / HTTP/1.1\r\n\r\n");
    }

    #[tokio::test]
    async fn wrong_key_rejected() {
        let psk_a = [1u8; 32];
        let psk_b = [2u8; 32];
        let (mut a, mut b) = tokio::io::duplex(4096);
        let t1 = tokio::spawn(async move { client_handshake(&mut a, &psk_a).await.map(|_| ()) });
        let r2 = server_handshake(&mut b, &psk_b).await;
        let r1 = t1.await.unwrap();
        assert!(r1.is_err());
        assert!(r2.is_err());
    }

    #[test]
    fn psk_formats() {
        let hex = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
        let k = parse_psk(hex).unwrap();
        assert_eq!(k[0], 0);
        assert_eq!(k[31], 0xff);
        assert_eq!(psk_to_hex(&k), hex);
        // Любой непустой текст — ключ: SHA-256 от UTF-8 (так же в Android Crypto.parseKey).
        let t = parse_psk("  мой-ключ 123  ").unwrap();
        assert_eq!(psk_to_hex(&t), psk_to_hex(&parse_psk("мой-ключ 123").unwrap()));
        assert_ne!(psk_to_hex(&t), psk_to_hex(&parse_psk("мой-ключ 124").unwrap()));
        let base64 = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
        assert_eq!(psk_to_hex(&parse_psk(base64).unwrap()), "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f");
        assert!(parse_psk("   ").is_err());
        let g = generate_key_text();
        assert_eq!(g.chars().count(), 60);
        assert!(g.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(g, generate_key_text());
        assert!(parse_psk(&g).is_ok());
    }
}
