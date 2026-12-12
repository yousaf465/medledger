# Backups when Docker or the internet is unavailable

Windows and Android keep local records and downloaded lab scans after pairing. Once a user has signed in online on that device with MedLedger 2.3, they can sign in again with the same password while Docker is unavailable. The app checks the saved password verifier locally and keeps a signed offline authorization for **365 days**. Existing 2.2 accounts need one online sign-in after the upgrade to renew the authorization; an invalid password never falls back to offline access. Pending entries synchronize automatically when Docker returns. Do not uninstall either app or clear its local data while entries are pending. Monthly random draws and account administration require the Docker server.

Offline sign-in is tied to the clinic and device. If the server remains unavailable past the authorization expiry, restore access by reconnecting the original Docker server and signing in online. The browser web app depends on Docker and cannot save entries offline.

## Android → Google Drive

In the Android app, open **Settings → Save backup to Google Drive / Files**. Android's document picker appears. Select **Google Drive**, choose a private clinic folder and save the JSON file. The Google Drive app must be installed and signed in on the phone; it can upload after connectivity returns. Each export contains this phone's latest local records, queued changes and locally cached PDF/JPEG/PNG scans. It lists missing reports when a scan has not yet downloaded from another device. Keep the original app installed after exporting. Android backups are manual; Android does not receive unattended Drive access. If the Drive provider is not available, save to Files and upload it when connected.

## Windows → Google Drive

Install and sign in to **Google Drive for desktop**. In MedLedger's **Settings → Google Drive backup → Choose Drive backup folder**, select a dedicated folder within Drive. MedLedger writes a JSON backup after changes and every 15 minutes while the app is open. The files remain on the PC and Drive uploads them after the internet reconnects. Use **Back up now** for an immediate snapshot. Exports include locally available lab scans. The app reports the local save; check Drive separately for upload completion. Never put the live SQLite database in Drive.

## Docker/Dockge → Google Drive

The existing Docker container can export a consistent JSON backup through its authenticated API. On the **Docker/Dockge host**, install `rclone` and `python3`, then configure your own Google Drive remote as `gdrive` using `rclone config` (one-time account authorization). Use a dedicated restricted folder; for extra protection use an rclone `crypt` remote. The Google credentials remain on the host, never in MedLedger, Docker Compose or GitHub.

Copy `backup-google-drive.sh` from the [repository](https://github.com/yousaf465/medledger/blob/main/backup-google-drive.sh) to the host. Run as a user who can access Docker and the configured rclone remote:

```bash
MEDLEDGER_RCLONE_REMOTE='gdrive:MedLedger/Docker' bash backup-google-drive.sh
```

By default it reads `/opt/stacks/medledger-server`, retains a timestamped local copy under `/var/backups/medledger/drive`, then uploads that exact file with `rclone copyto`. If upload fails, the local backup remains. To automate, schedule the same command daily with the host's cron/systemd timer, under the user who configured rclone. Use `MEDLEDGER_STACK_DIR` and `MEDLEDGER_BACKUP_DIR` when your paths differ. Example cron entry at 03:15 each day (host time):

```cron
15 3 * * * MEDLEDGER_RCLONE_REMOTE=gdrive:MedLedger/Docker /bin/bash /opt/stacks/medledger-server/backup-google-drive.sh >> /var/log/medledger-drive-backup.log 2>&1
```

Place the script in the stack folder using `curl -fsSL https://raw.githubusercontent.com/yousaf465/medledger/main/backup-google-drive.sh -o /opt/stacks/medledger-server/backup-google-drive.sh` before using this cron example. Each machine's backup is independent. A Docker backup includes scanned reports that already reached Docker; pending local device scans are listed as `missingFiles`. Restore a paired clinic only using the documented stopped-server recovery steps, never by importing an old backup over a live clinic.
