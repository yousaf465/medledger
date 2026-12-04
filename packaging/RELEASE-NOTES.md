MedLedger 2.1 — shared accounts and offline dispensing.

Downloads:
- **MedLedger-Setup.exe**: Windows x64 installer. It is not Authenticode-signed.
- **MedLedger-Windows-Portable.zip**: extract the entire folder and run MedLedger.exe.
- **MedLedger-Android.apk**: signed Android 8+ app, using the original MedLedger signing certificate.
- **MedLedger-Docker-amd64.tar.gz**: prebuilt Linux x86-64 Docker image (`docker load` after decompression).
- **MedLedger-Source.zip**: complete source for this release.
- **MedLedger-Install.sh**: fresh install or `--upgrade` on an existing Docker/Dockge host.
- **SHA256SUMS**: download checksums.

Container tag: `ghcr.io/yousaf465/medledger:2.1.0` (also tagged `latest`).
If GitHub Packages has not been made public by the owner, the installer automatically
uses the public release image archive instead. No registry login is needed for that route.

Update Docker before the Windows and Android clients. Keep the data volume and
existing .env. Read SHARED-ACCOUNTS-SETUP.md before upgrading.

The APK is the supplied, signed 2.1.0 build. The pipeline verifies its signature,
checksum and source-input manifest instead of putting its private signing key in
GitHub. Future Android source changes require a newly signed APK and manifest.

Automated tests and container startup are checked by the release workflow.
Physical-device UI and thermal printing still need testing on your equipment.
