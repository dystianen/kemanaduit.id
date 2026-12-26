#!/usr/bin/env bash
# Daftarkan webhook Telegram ke $PUBLIC_URL/telegram/webhook. Jalankan dari root repo.
set -euo pipefail

cd "$(dirname "$0")/.."
ENV_FILE=.env
[ -f "$ENV_FILE" ] || ENV_FILE=backend/.env
if [ ! -f "$ENV_FILE" ]; then
  echo ".env tidak ditemukan (dicari di ./.env dan backend/.env)" >&2
  exit 1
fi

# Baca hanya key yang dibutuhkan (.env tidak dieksekusi sebagai shell).
read_env() {
  local key=$1 line val=""
  while IFS= read -r line || [ -n "$line" ]; do
    line=${line%$'\r'}
    case $line in
      "$key="*) val=${line#"$key="} ;;
    esac
  done < "$ENV_FILE"
  if [ "${#val}" -ge 2 ]; then
    case $val in
      \"*\") val=${val:1:${#val}-2} ;;
      \'*\') val=${val:1:${#val}-2} ;;
    esac
  fi
  printf '%s' "$val"
}

TELEGRAM_BOT_TOKEN=$(read_env TELEGRAM_BOT_TOKEN)
PUBLIC_URL=$(read_env PUBLIC_URL)
TELEGRAM_WEBHOOK_SECRET=$(read_env TELEGRAM_WEBHOOK_SECRET)

: "${TELEGRAM_BOT_TOKEN:?TELEGRAM_BOT_TOKEN belum diisi di .env}"
: "${PUBLIC_URL:?PUBLIC_URL belum diisi di .env}"
: "${TELEGRAM_WEBHOOK_SECRET:?TELEGRAM_WEBHOOK_SECRET belum diisi di .env}"

# URL (berisi token) dikirim lewat stdin supaya tidak muncul di argv.
set +e
response=$(printf 'url = "https://api.telegram.org/bot%s/setWebhook"\n' "$TELEGRAM_BOT_TOKEN" |
  curl -sS --fail-with-body --config - \
    --data-urlencode "url=${PUBLIC_URL%/}/telegram/webhook" \
    --data-urlencode "secret_token=${TELEGRAM_WEBHOOK_SECRET}" \
    --data-urlencode 'allowed_updates=["message","callback_query"]' 2>&1)
status=$?
set -e

if [ "$status" -ne 0 ] || ! printf '%s' "$response" | grep -q '"ok":[[:space:]]*true'; then
  echo "setWebhook gagal:" >&2
  # Pastikan token tidak ikut tercetak.
  printf '%s\n' "${response//$TELEGRAM_BOT_TOKEN/***}" >&2
  exit 1
fi
printf '%s\n' "$response"
