Windows and Android now automatically use a previously verified local account when Docker is unavailable. New offline authorizations last 365 days after an online sign-in with the upgraded server. Password errors never silently fall back to offline access. Local entries synchronize after reconnection.

Backups to Google Drive: save Android JSON backups through Android’s Drive/Files picker, configure a Windows Drive for desktop backup folder in Settings, and use the included host-side rclone script for Docker. Docker backups include scanned reports received by the server and retain a local snapshot if Drive upload fails.

Adds employee medical profiles, hiring checks, scanned reports, monthly random sampling and clinician-issued A4 fitness certificates across Windows, Android and Docker.

- Hiring checklist: CBC, LFT, RFTs, Hep B, Hep C, HIV and CXR, with configurable additional tests.
- Independent blood, hand/nail and urine drug-screen rotations; no repeated employee until the active pool has completed its rotation. Saved monthly lists cannot be redrawn.
- PDF/JPEG/PNG scan attachments, local storage and automatic upload/download after reconnection.
- Clinician role, account attribution, hiring-result review and fitness decision before certificate generation.
- Existing records, shared accounts, offline entry, dark/black themes and font options are retained.

Read [Medical setup](https://github.com/yousaf465/medledger/blob/main/MEDICAL-SETUP.md). Monthly draws require a connection to Docker; results and downloaded reports work offline in the native apps. Default monthly count is 5 per type and can be changed. Scans are limited to 5 MB each.

Upgrade Docker first, then both native apps. Preserve the existing Docker volume and app data. The APK uses the original signing certificate; the Windows installer is not Authenticode-signed. Automated model/API/offline-sync checks and browser workflow checks are included in validation; physical phone, Windows and printer testing remains necessary.

Docker image: `ghcr.io/yousaf465/medledger:2.3.0` (Linux amd64).

On your existing Docker/Dockge host:

```sh
curl -fsSL https://raw.githubusercontent.com/yousaf465/medledger/main/install.sh -o /tmp/medledger-install.sh && bash /tmp/medledger-install.sh --upgrade
```

Omit `--upgrade` for a fresh installation. The upgrade preserves the existing configuration and data volume and takes a stopped-server backup under `/var/backups/medledger/`.
