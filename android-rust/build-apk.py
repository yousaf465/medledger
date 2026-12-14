"""Package the native Rust preview for arm64 Android. CI signing is disposable.

Production releases require a persistent private signing key and a tested data migration.
"""
from pathlib import Path
import os, subprocess, tempfile, zipfile

ROOT = Path(__file__).resolve().parent
SDK = Path(os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT", ""))
TOOLS = SDK / "build-tools/35.0.0"
PLATFORM = SDK / "platforms/android-35/android.jar"
LIB = ROOT / "target/aarch64-linux-android/release/libmedledger_android.so"
EMULATOR_LIB = ROOT / "target/i686-linux-android/release/libmedledger_android.so"
OUT = ROOT / "out"
OUT.mkdir(exist_ok=True)

def run(*args):
    subprocess.run([str(x) for x in args], check=True)

if not LIB.is_file() or not PLATFORM.is_file():
    raise SystemExit("Build the Rust aarch64 library and install Android SDK 35 first.")
unsigned = OUT / "unsigned.apk"
with tempfile.TemporaryDirectory() as tmp:
    tmp = Path(tmp)
    run(TOOLS / "aapt2", "link", "-o", unsigned, "--manifest", ROOT / "app/src/main/AndroidManifest.xml", "-I", PLATFORM,
        "--min-sdk-version", "26", "--target-sdk-version", "35")
    with zipfile.ZipFile(unsigned, "a", zipfile.ZIP_STORED) as apk:
        apk.write(LIB, "lib/arm64-v8a/libmedledger_android.so")
        if EMULATOR_LIB.is_file():
            apk.write(EMULATOR_LIB, "lib/x86/libmedledger_android.so")
    aligned = OUT / "aligned.apk"
    run(TOOLS / "zipalign", "-f", "4", unsigned, aligned)
    password = "medledger-rust-preview-only"
    key = tmp / "preview.p12"
    run("keytool", "-genkeypair", "-alias", "preview", "-keyalg", "RSA", "-keysize", "3072",
        "-validity", "30", "-keystore", key, "-storetype", "PKCS12", "-storepass", password,
        "-keypass", password, "-dname", "CN=MedLedger Rust Test Preview", "-noprompt")
    apk = OUT / "MedLedger-Rust-Android-Preview.apk"
    run("java", "-jar", TOOLS / "lib/apksigner.jar", "sign", "--ks", key, "--ks-key-alias", "preview",
        "--ks-pass", "pass:" + password, "--out", apk, aligned)
    run("java", "-jar", TOOLS / "lib/apksigner.jar", "verify", "--verbose", apk)
    print(apk)
