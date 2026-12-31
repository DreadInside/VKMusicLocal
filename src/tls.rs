//! Вшитые TLS-материалы публичного листенера: свой CA, серверный сертификат,
//! клиентский сертификат для Android-приложения (mTLS) и ключ внутреннего слоя.
//! Ничего не генерируется на месте и не читается с диска — сервер можно копировать на любой ПК.

use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::WebPkiClientVerifier;
use rustls::ServerConfig;

use crate::config;

pub const CA_CERT: &str = "ca.crt";
pub const SERVER_CERT: &str = "server.crt";
pub const SERVER_KEY: &str = "server.key";
pub const CLIENT_CERT: &str = "client.crt";
pub const CLIENT_KEY: &str = "client.key";

const CA_CERT_PEM: &str = include_str!("embedded/ca.crt");
const SERVER_CERT_PEM: &str = include_str!("embedded/server.crt");
const SERVER_KEY_PEM: &str = include_str!("embedded/server.key");
const CLIENT_CERT_PEM: &str = include_str!("embedded/client.crt");
const CLIENT_KEY_PEM: &str = include_str!("embedded/client.key");

/// Единый файл доступа для Android-клиента: ключ Кузнечика + CA + сертификат и ключ клиента.
pub fn client_bundle() -> String {
    client_bundle_with(config::DEFAULT_INNER_KEY_HEX)
}

fn client_bundle_with(key: &str) -> String {
    format!(
        "# VKMusicLocal — файл доступа клиента (Настройки → Загрузить файл доступа)\n# Ключ доступа (любой текст — тот же, что в окне сервера «Ключ доступа»)\n{}\n# CA\n{}# Сертификат клиента\n{}# Ключ клиента\n{}",
        key.trim(), CA_CERT_PEM, CLIENT_CERT_PEM, CLIENT_KEY_PEM
    )
}

/// Выгружает материалы в `dir` (для раздачи/архива): вшитые сертификаты и действующий ключ
/// доступа из `config.toml` (или встроенный, если ключ в настройках не задан). Ничего не генерирует.
pub fn export_certs(dir: &Path) -> Result<(), String> {
    let cfg = config::Config::load_or_init(&config::config_path(&config::app_dir()));
    let key = config::effective_access_key(&cfg);
    std::fs::create_dir_all(dir).map_err(|e| format!("Не удалось создать папку {}: {e}", dir.display()))?;
    let write = |name: &str, text: &str| -> Result<(), String> {
        std::fs::write(dir.join(name), text).map_err(|e| format!("Не удалось записать {name}: {e}"))
    };
    write(CA_CERT, CA_CERT_PEM)?;
    write(SERVER_CERT, SERVER_CERT_PEM)?;
    write(SERVER_KEY, SERVER_KEY_PEM)?;
    write(CLIENT_CERT, CLIENT_CERT_PEM)?;
    write(CLIENT_KEY, CLIENT_KEY_PEM)?;
    write("inner.key", &format!("{}\n", key))?;
    write("client-bundle.txt", &client_bundle_with(&key))?;
    Ok(())
}

fn certs_from_pem(data: &[u8], what: &str) -> Result<Vec<CertificateDer<'static>>, String> {
    let mut reader = BufReader::new(data);
    let certs: Result<Vec<_>, _> = rustls_pemfile::certs(&mut reader).collect();
    let certs = certs.map_err(|e| format!("Некорректный сертификат {what}: {e}"))?;
    if certs.is_empty() {
        return Err(format!("В {what} нет сертификатов"));
    }
    Ok(certs)
}

fn key_from_pem(data: &[u8], what: &str) -> Result<PrivateKeyDer<'static>, String> {
    let mut reader = BufReader::new(data);
    rustls_pemfile::private_key(&mut reader)
        .map_err(|e| format!("Некорректный ключ {what}: {e}"))?
        .ok_or_else(|| format!("В {what} нет приватного ключа"))
}

/// Строит rustls-конфиг с обязательной проверкой клиентского сертификата (mTLS).
pub fn build_server_config() -> Result<Arc<ServerConfig>, String> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let ca_certs = certs_from_pem(CA_CERT_PEM.as_bytes(), CA_CERT)?;
    let mut roots = rustls::RootCertStore::empty();
    for c in ca_certs {
        roots.add(c).map_err(|e| format!("Не удалось добавить CA: {e}"))?;
    }
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
        .build()
        .map_err(|e| format!("Не удалось создать проверку клиентских сертификатов: {e}"))?;
    let server_certs = certs_from_pem(SERVER_CERT_PEM.as_bytes(), SERVER_CERT)?;
    let server_key = key_from_pem(SERVER_KEY_PEM.as_bytes(), SERVER_KEY)?;
    let mut cfg = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("TLS: {e}"))?
        .with_client_cert_verifier(verifier)
        .with_single_cert(server_certs, server_key)
        .map_err(|e| format!("TLS: {e}"))?;
    cfg.max_early_data_size = 0;
    Ok(Arc::new(cfg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_material_builds_config() {
        let cfg = build_server_config().unwrap();
        assert!(cfg.max_early_data_size == 0);
        assert!(client_bundle().contains(config::DEFAULT_INNER_KEY_HEX));
        assert!(client_bundle().contains("BEGIN CERTIFICATE"));
    }
}
