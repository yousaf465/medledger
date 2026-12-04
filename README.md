# MedLedger

Medicine inventory and dispensing for hotel employees. Version **2.1.0** includes
Windows, Android and a Docker web server with shared staff accounts.

## Features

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
the stack. The image builds locally; no registry image is currently published.
Preserve the existing data volume, port mapping and .env when upgrading.

Read [Docker setup](DOCKER-README.md) and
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

The last release passed 43 automated tests. Physical-device UI and printer testing
is still required.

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
sign-in lasts seven days after online sign-in. Account changes reach disconnected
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
