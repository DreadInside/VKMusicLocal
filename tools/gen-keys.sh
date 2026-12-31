#!/usr/bin/env bash
# Генерация НОВЫХ ключей аутентификации VKMusicLocal (CA, сервер, клиент, ключ Кузнечика).
#
# Что создаётся:
#   src/embedded/ca.crt          — корневой сертификат (CA), им подписаны серверный и клиентский
#   src/embedded/server.crt/key  — сертификат сервера (вшивается в exe)
#   src/embedded/client.crt/key  — клиентский сертификат для mTLS (вшивается в exe и в APK)
#   client/app/src/main/assets/certs/{ca.crt,client.crt,client.key} — то же для Android-клиента
#   src/embedded/inner.key       — текстовый ключ доступа (60 символов; в репозиторий не входит)
#
# Скрипт сам подставляет ключ в src/config.rs (DEFAULT_INNER_KEY_HEX) и в
# client/.../Prefs.java (DEFAULT_PSK_HEX).
#
# Требования: bash и openssl (подойдёт Git for Windows: "C:\Program Files\Git\bin\bash.exe").
# Запуск из корня проекта:  bash tools/gen-keys.sh
# CA-ключ (ca.key) НЕ сохраняется в репозитории — он нужен только для подписи и удаляется.
#
# В серверном сертификате SAN — только localhost / vkml-server / 127.0.0.1:
# никаких LAN-IP в публичном репозитории. Клиент SAN не проверяет (любой IP сервера).

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
EMB="$ROOT/src/embedded"
AND="$ROOT/client/app/src/main/assets/certs"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

ORG="${VKML_ORG:-VKMusicLocal}"
CA_CN="${VKML_CA_CN:-$ORG Local CA}"
SERVER_CN="${VKML_SERVER_CN:-vkml-server}"
CLIENT_CN="${VKML_CLIENT_CN:-vkml-client}"
DAYS="${VKML_DAYS:-7300}"

mkdir -p "$EMB" "$AND"

cat > "$TMP/ca.cnf" <<EOF
[req]
distinguished_name = dn
x509_extensions = v3_ca
prompt = no
[dn]
CN = $CA_CN
O = $ORG
[v3_ca]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
EOF

cat > "$TMP/server.cnf" <<EOF
[req]
distinguished_name = dn
prompt = no
[dn]
CN = $SERVER_CN
[v3_leaf]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectAltName = DNS:localhost, DNS:$SERVER_CN, IP:127.0.0.1
authorityKeyIdentifier = keyid, issuer
subjectKeyIdentifier = hash
EOF

cat > "$TMP/client.cnf" <<EOF
[req]
distinguished_name = dn
prompt = no
[dn]
CN = $CLIENT_CN
[v3_leaf]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature
extendedKeyUsage = clientAuth
authorityKeyIdentifier = keyid, issuer
subjectKeyIdentifier = hash
EOF

# Ключи генерируются через genpkey — сразу в PKCS#8 (-----BEGIN PRIVATE KEY-----).
# Старый ecparam выдаёт SEC1 (-----BEGIN EC PRIVATE KEY-----), который не понимает
# Android-клиент (Tunnel.loadKey: PKCS8EncodedKeySpec) — «Error parsing private key».
echo "1/4 CA..."
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -out "$TMP/ca.key" 2>/dev/null
openssl req -new -x509 -key "$TMP/ca.key" -out "$TMP/ca.crt" -days "$DAYS" -sha384 -config "$TMP/ca.cnf" 2>/dev/null

echo "2/4 Сертификат сервера..."
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -out "$TMP/server.key" 2>/dev/null
openssl req -new -key "$TMP/server.key" -out "$TMP/server.csr" -config "$TMP/server.cnf" 2>/dev/null
openssl x509 -req -in "$TMP/server.csr" -CA "$TMP/ca.crt" -CAkey "$TMP/ca.key" -CAcreateserial \
  -out "$TMP/server.crt" -days "$DAYS" -sha384 -extfile "$TMP/server.cnf" -extensions v3_leaf 2>/dev/null

echo "3/4 Сертификат клиента (mTLS)..."
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -out "$TMP/client.key" 2>/dev/null
openssl req -new -key "$TMP/client.key" -out "$TMP/client.csr" -config "$TMP/client.cnf" 2>/dev/null
openssl x509 -req -in "$TMP/client.csr" -CA "$TMP/ca.crt" -CAkey "$TMP/ca.key" -CAcreateserial \
  -out "$TMP/client.crt" -days "$DAYS" -sha384 -extfile "$TMP/client.cnf" -extensions v3_leaf 2>/dev/null

echo "4/4 Ключ доступа (текст, 60 символов: A-Z a-z 0-9)..."
# Ключ — обычный текст; из него SHA-256 даёт 256-битный PSK «Кузнечика-EAX».
if command -v openssl >/dev/null 2>&1; then
  INNER_KEY="$(openssl rand -base64 48 | tr -dc 'A-Za-z0-9' | head -c 60)"
else
  INNER_KEY="$(head -c 64 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 60)"
fi
if [ "${#INNER_KEY}" -ne 60 ]; then
  echo "ОШИБКА: не удалось сгенерировать ключ из 60 символов" >&2
  exit 1
fi

cp "$TMP/ca.crt"     "$EMB/ca.crt"
cp "$TMP/server.crt" "$EMB/server.crt"
cp "$TMP/server.key" "$EMB/server.key"
cp "$TMP/client.crt" "$EMB/client.crt"
cp "$TMP/client.key" "$EMB/client.key"
printf '%s\n' "$INNER_KEY" > "$EMB/inner.key"

cp "$TMP/ca.crt"     "$AND/ca.crt"
cp "$TMP/client.crt" "$AND/client.crt"
cp "$TMP/client.key" "$AND/client.key"

# Android-клиент умеет читать только PKCS#8 (-----BEGIN PRIVATE KEY-----).
for k in "$EMB/server.key" "$EMB/client.key" "$AND/client.key"; do
  if ! head -n 1 "$k" | grep -q -- "-----BEGIN PRIVATE KEY-----"; then
    echo "ОШИБКА: $k не в формате PKCS#8 (нужен -----BEGIN PRIVATE KEY-----)" >&2
    exit 1
  fi
done

if [ -f "$ROOT/src/config.rs" ]; then
  sed -i -E "s/pub const DEFAULT_INNER_KEY_HEX: &str = \"[^\"]*\";/pub const DEFAULT_INNER_KEY_HEX: \&str = \"$INNER_KEY\";/" "$ROOT/src/config.rs"
fi
PREF_JAVA="$ROOT/client/app/src/main/java/com/vk/localmusic/Prefs.java"
if [ -f "$PREF_JAVA" ]; then
  sed -i -E "s/(DEFAULT_PSK_HEX = \")[^\"]*(\")/\1$INNER_KEY\2/" "$PREF_JAVA"
fi

echo
echo "Готово. Новый ключ доступа (DEFAULT_INNER_KEY_HEX):"
echo "  $INNER_KEY"
echo "Проверьте отпечаток нового CA:"
openssl x509 -in "$EMB/ca.crt" -noout -fingerprint -sha256
echo "Не забудьте: старые APK/клиенты с прежними сертификатами к новому серверу не подключатся."
