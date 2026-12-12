# MedLedger

Medicine inventory and dispensing for hotel employees. Version **2.3.0** includes
Windows, Android and a Docker web server with shared staff accounts.

## Features

- Medical profiles, configurable hiring tests and clinician-issued A4 fitness certificates.
- Monthly blood, hand/nail and urine drug-screen sampling with independent no-repeat rotations.
- PDF/JPEG/PNG lab scans stored locally and synchronized between native apps and Docker.
- [Medical profiles and sampling setup](MEDICAL-SETUP.md).

- Employee records, Excel import and Clock ID lookup.
- Medicine batches, expiry dates, stock movements and corrections.
- Partial-name searches, reports, CSV exports and 58/80 mm thermal slips.
- Automatic dispenser attribution from the signed-in account.
- Windows/Android offline entry and automatic server synchronization.
- Review of conflicting edits and stock shortages without losing receipts.
- Light, dark and black themes, font selection and font size controls.

## Docker / Dockge

Use Docker Engine and Compose v2. Copy `.env.example` to `.env`, choose a unique
administrator password of at least 16 characters and set `BIND_IP` for LAN access.
The default bind address is loopback only.

```sh
cp .env.example .env
# Edit .env before starting.
docker compose up -d --build
```

For Dockge, put the entire source in its configured stacks directory and scan for
the stack. The image builds locally; the release workflow publishes a prebuilt image as well.
Preserve the existing data volume, port mapping and .env when upgrading.

Read [Google Drive backup options](GOOGLE-DRIVE-BACKUP.md) and [Docker setup](DOCKER-README.md) and
[shared accounts / upgrade instructions](SHARED-ACCOUNTS-SETUP.md).

## Development

Use Node.js 24.22.3 and npm:

```sh
npm ci --ignore-scripts
npm run build
npm run build:web
npm run build:android-ui
npm test
```

Automated tests cover inventory, accounts, offline sync, sampling rotations, clinical
record checks and scanned-file transfer. Physical-device and printer testing is still required.

## Windows build

On Windows, install dependencies with Electron's install script enabled:

```sh
npm ci
npm run package:win
```

Distribute the entire generated `release/MedLedger-win-<architecture>` folder.

## Android build

Install Python 3, JDK 17+, Android SDK Platform 35 and Build Tools 35.0.0.
Set `ANDROID_SDK_ROOT`, install npm dependencies, then run:

```sh
python android/build-apk.py
```

The build generates a signing key if none exists. Keep the key and password
private and backed up: updates must use the same key. Signing material is not
included here. A new signing key cannot update an APK signed by another key.

## Accounts and offline use

Sign in with the Docker administrator credentials and open **Settings > Shared
user accounts**. Each user must sign in online once per device. Cached offline
sign-in lasts 365 days after online sign-in. Account changes reach disconnected
devices when they reconnect; already-saved records are preserved.

Android live sync runs while the app is open. The browser interface needs a server
connection to save. Read [sync and recovery](REALTIME-SYNC-SETUP.md).

Back up the entire stopped server data volume as well as JSON exports. JSON does
not preserve accounts, pairing tokens or signing keys. Local clinic databases are
not encrypted by this release. Use HTTPS or an encrypted private network remotely.

## Source and licensing

No open-source licence has been selected; `package.json` declares `UNLICENSED`.
Third-party notices are in `THIRD-PARTY-LICENSES` and generated bundle notices.
Never commit clinic data, exported backups, .env files, passwords or signing keys.

## Downloads and one-command Docker installation

[Latest release downloads](https://github.com/yousaf465/medledger/releases/latest)
include the Windows installer, portable Windows ZIP, signed Android APK and Linux
amd64 Docker image archive after the release workflow succeeds.

Image: `ghcr.io/yousaf465/medledger:2.3.0`. The release archive is a public fallback
if the GHCR package has not yet been made public in GitHub package settings.

On an existing Docker/Dockge host, run in its root console:

```bash
curl -fsSL https://raw.githubusercontent.com/yousaf465/medledger/main/install.sh -o /tmp/medledger-install.sh && bash /tmp/medledger-install.sh
```

For an **existing MedLedger stack**, use:

```bash
curl -fsSL https://raw.githubusercontent.com/yousaf465/medledger/main/install.sh -o /tmp/medledger-install.sh && bash /tmp/medledger-install.sh --upgrade
```

The default stack path is `/opt/stacks/medledger-server`; a fresh install uses port
8085. Override with `MEDLEDGER_STACK_DIR` and `MEDLEDGER_PORT` if needed. The upgrade
keeps the original .env, port mapping and volume, backs up the stopped container's
/data directory, and adds a managed image override. Use Dockge Scan Stacks Folder.
The backup directory contains private clinic data and configuration; protect it.
Docker itself must already be installed. This image is for Linux x86-64/amd64.

The Windows installer is not Authenticode-signed. Android uses the original
MedLedger certificate. The release workflow verifies the supplied signed APK
against its checksum and source manifest; it does not store its private key.
Source changes require a freshly signed APK and updated manifest before another
release. Releases are triggered by changes to release inputs/workflow or manually
from Actions. Published release binaries are not silently replaced on reruns.
