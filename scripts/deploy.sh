#!/bin/bash
# Deploy satu commit ke server produksi. Dijalankan DI SERVER, biasanya oleh CI:
#   ssh server 'bash -s <commit>' < scripts/deploy.sh
#
# Alur: backup DB -> clone release baru -> build hanya image yang berubah
# (sisanya di-retag dari release aktif) -> pindah `current` -> up --wait.
# Kalau tidak healthy, `current` dikembalikan ke release lama.
# Tidak pernah menjalankan `down -v`.
set -euo pipefail

# Semua isi di dalam main(): saat dijalankan lewat `bash -s` script dibaca dari stdin,
# jadi bash harus membaca seluruhnya dulu, dan perintah di dalam (docker exec, dll.)
# diberi stdin /dev/null supaya tidak "memakan" sisa script.
main() {
  COMMIT=${1:?pakai: deploy.sh <commit>}
  B=${DEPLOY_BASE:-/opt/apps/kemanaduit}
  REPO=${DEPLOY_REPO:-https://github.com/dystianen/kemanaduit.id.git}
  C=${COMMIT:0:7}
  log() { echo "[deploy $C] $*"; }

  PREV_DIR=$(readlink -f "$B/current")
  PREV_REL=$(basename "$PREV_DIR")
  PREV=${PREV_REL##*-}
  if [ "$PREV" = "$C" ]; then
    log "sudah aktif, tidak ada yang dikerjakan"
    exit 0
  fi

  TS=$(date -u +%Y%m%d-%H%M%S)
  REL=$(date -u +%Y%m%d)-$C
  R=$B/releases/$REL

  log "backup database"
  BACKUP=$B/shared/backups/$TS-pre-$C.sql.gz
  "$B/dc" exec -T db pg_dump -U cashtracker cashtracker | gzip > "$BACKUP"
  [ -s "$BACKUP" ] || { log "backup kosong, batal"; exit 1; }

  log "siapkan release $REL"
  if [ ! -d "$R" ]; then
    git clone -q "$REPO" "$R"
  fi
  git -C "$R" fetch -q origin
  git -C "$R" checkout -q "$COMMIT"
  ln -sfn "$B/shared/.env" "$R/.env"
  ln -sfn "$B/shared/compose.override.yaml" "$R/compose.override.yaml"
  echo "IMAGE_TAG=$C" > "$R/release.env"

  # Bagian mana yang berubah sejak release aktif? Kalau tidak bisa dibandingkan, build semua.
  CHANGED=$(git -C "$R" diff --name-only "$PREV" "$COMMIT" 2>/dev/null || echo "backend/ frontend/")
  build_or_retag() { # service, path regex
    local svc=$1 re=$2
    if grep -qE "$re" <<<"$CHANGED" || ! sudo docker image inspect "kemanaduit-$svc:$PREV" >/dev/null 2>&1; then
      log "build $svc"
      RELEASE=$R "$B/dc" build "$svc"
    else
      log "retag $svc dari $PREV"
      sudo docker tag "kemanaduit-$svc:$PREV" "kemanaduit-$svc:$C"
    fi
  }
  build_or_retag backend '^backend/'
  build_or_retag web '^(frontend/|Caddyfile)'

  log "aktifkan"
  ln -sfn "releases/$REL" "$B/current"
  if ! "$B/dc" up -d --no-build --wait; then
    log "GAGAL healthy, rollback ke $PREV_REL"
    ln -sfn "releases/$PREV_REL" "$B/current"
    "$B/dc" up -d --no-build --wait || true
    exit 1
  fi

  # Catat di DEPLOY.md (catatan operasional di server, bukan di repo).
  NOW=$(date -u '+%Y-%m-%d %H:%M UTC')
  MSG=$(git -C "$R" log -1 --format=%s "$COMMIT")
  D=$B/DEPLOY.md
  if [ -f "$D" ]; then
    sed -i "s|^- Commit aktif: \([0-9a-f]*\) (update [^)]*); sebelumnya |- Commit aktif: $C (update $NOW); sebelumnya \1, |" "$D"
    sed -i "s|^- Release: \`[^\`]*\`|- Release: \`$R\`|" "$D"
    ENTRY="- $NOW: $PREV -> $C ($MSG). Via scripts/deploy.sh. Backup: shared/backups/$(basename "$BACKUP").\n  Rollback: arahkan current ke releases/$PREV_REL lalu dc up -d --no-build --wait."
    # Sisipkan setelah entri riwayat deploy terakhir (baris "  Rollback: ...").
    LAST=$(grep -n '^  Rollback:' "$D" | tail -1 | cut -d: -f1)
    if [ -n "$LAST" ]; then
      sed -i "${LAST}a $ENTRY" "$D"
    else
      printf '%b\n' "$ENTRY" >> "$D"
    fi
  fi

  # Simpan 5 release terakhir; image dari release yang dihapus ikut dibuang.
  cd "$B/releases"
  # Urut menurut waktu dibuat (nama folder tidak urut dalam satu tanggal).
  ls -1dt */ | sed 's|/$||' | tail -n +6 | while read -r old; do
    [ "$old" = "$REL" ] || [ "$old" = "$PREV_REL" ] && continue
    t=${old##*-}
    log "hapus release lama $old"
    rm -rf "${B:?}/releases/$old"
    sudo docker rmi "kemanaduit-backend:$t" "kemanaduit-web:$t" >/dev/null 2>&1 || true
  done

  log "selesai: $(sudo docker ps --format '{{.Names}} {{.Status}}' | tr '\n' ';')"
}

main "$@" </dev/null
