"""Ensure the supplied signed APK matches the reviewed version and source inputs."""
import hashlib, json
from pathlib import Path
root = Path(__file__).resolve().parent.parent
manifest = json.loads((root / 'release-input/android-manifest.json').read_text())
assert json.loads((root / 'package.json').read_text())['version'] == manifest['version'], 'Supply a signed APK for this version'
for name, expected in manifest['files'].items():
    assert hashlib.sha256((root / name).read_bytes()).hexdigest() == expected, 'APK/source mismatch: ' + name
print('Signed APK and source manifest match version ' + manifest['version'])
