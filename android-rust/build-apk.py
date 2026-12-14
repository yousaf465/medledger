"""Package an Android GameActivity preview after building Rust libraries.

Example: cargo build --release --target aarch64-linux-android --manifest-path android-rust/Cargo.toml
         python3 android-rust/build-apk.py
Gradle provides the GameActivity IME bridge needed for every text field.
"""
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parent
for target, abi in (("aarch64-linux-android", "arm64-v8a"), ("i686-linux-android", "x86")):
    source = ROOT / "target" / target / "release" / "libmedledger_android.so"
    if source.is_file():
        destination = ROOT / "app" / "src" / "main" / "jniLibs" / abi
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)
if not (ROOT / "app/src/main/jniLibs/arm64-v8a/libmedledger_android.so").is_file():
    raise SystemExit("Build the Rust arm64 library first.")
subprocess.run(["gradle", "-p", str(ROOT), ":app:assembleRelease", "--no-daemon"], check=True)
output = ROOT / "out" / "MedLedger-Rust-Android-Preview.apk"
output.parent.mkdir(exist_ok=True)
shutil.copy2(ROOT / "app/build/outputs/apk/release/app-release.apk", output)
print(output)
