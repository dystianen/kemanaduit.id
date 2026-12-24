#!/usr/bin/env bash
# Daftarkan webhook Telegram ke $PUBLIC_URL/telegram/webhook. Jalankan dari root repo.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ ! -f .env ]; then
  echo ".env tidak ditemukan" >&2
  exit 1
fi
set -a
. ./.env
set +a

: "${TELEGRAM_BOT_TOKEN:?TELEGRAM_BOT_TOKEN belum diisi di .env}"
: "${PUBLIC_URL:?PUBLIC_URL belum diisi di .env}"
: "${TELEGRAM_WEBHOOK_SECRET:?TELEGRAM_WEBHOOK_SECRET belum diisi di .env}"

curl -sS "https://api.telegram.org/bot${TELEGRAM_BOT_TOKEN}/setWebhook" \
  --data-urlencode "url=${PUBLIC_URL%/}/telegram/webhook" \
  --data-urlencode "secret_token=${TELEGRAM_WEBHOOK_SECRET}" \
  --data-urlencode 'allowed_updates=["message","callback_query"]'
echo
