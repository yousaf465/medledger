#!/usr/bin/env bash
# A manual or cron-triggered snapshot from the existing Dockge stack to rclone Drive.
set -Eeuo pipefail
umask 077
STACK_DIR="${MEDLEDGER_STACK_DIR:-/opt/stacks/medledger-server}"
BACKUP_DIR="${MEDLEDGER_BACKUP_DIR:-/var/backups/medledger/drive}"
REMOTE="${MEDLEDGER_RCLONE_REMOTE:-gdrive:MedLedger/Docker}"
[[ -f "$STACK_DIR/compose.yaml" && -f "$STACK_DIR/.env" ]] || { echo 'MedLedger Dockge stack not found.' >&2; exit 1; }
command -v docker >/dev/null && command -v rclone >/dev/null && command -v python3 >/dev/null || { echo 'Docker, rclone and python3 are required.' >&2; exit 1; }
[[ "$REMOTE" == *:* && "$REMOTE" != /* && "$REMOTE" != *'..'* ]] || { echo 'Configure an rclone remote name and Drive folder.' >&2; exit 1; }
mkdir -p -m 700 -- "$BACKUP_DIR"
cd "$STACK_DIR"
name="MedLedger-Docker-$(date -u +%Y%m%dT%H%M%SZ)-$$.json"
temp="$(mktemp "$BACKUP_DIR/.medledger-XXXXXXXX.tmp")"
trap 'rm -f -- "$temp"' EXIT
# Shell redirection creates a private file; authentication stays inside the container.
docker compose exec -T medledger node /app/docker-backup.cjs > "$temp"
python3 - "$temp" <<'PY'
import json,sys
with open(sys.argv[1],encoding='utf-8') as f: b=json.load(f)
assert b['format']=='MedLedger Local' and b['version']==1 and isinstance(b['state']['employees'],list)
if b.get('missingFiles'):print('Note: some scanned reports have not reached Docker yet; keep those devices online.',file=sys.stderr)
PY
mv -- "$temp" "$BACKUP_DIR/$name"
trap - EXIT
if rclone copyto "$BACKUP_DIR/$name" "$REMOTE/$name"; then
 echo "Backup saved locally at $BACKUP_DIR/$name and uploaded to $REMOTE/$name"
else
 echo "Drive upload failed. Local snapshot retained at $BACKUP_DIR/$name; rerun after reconnecting Drive." >&2
 exit 1
fi
