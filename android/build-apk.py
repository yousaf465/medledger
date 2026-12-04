"""Build on Windows/Linux using Python 3, JDK 17+, Android SDK Platform 35 and Build Tools 35.0.0.
Set ANDROID_SDK_ROOT (or ANDROID_HOME). Signing credentials in signing/ are private.
"""
from pathlib import Path
import os, subprocess, shutil, zipfile, secrets
ROOT=Path(__file__).resolve().parent
os.chdir(ROOT)
subprocess.run(['node',str(ROOT/'build-ui.cjs')],check=True)
sdk=Path(os.environ.get('ANDROID_SDK_ROOT',os.environ.get('ANDROID_HOME','')))
platform=sdk/'platforms/android-35/android.jar';tools=sdk/'build-tools/35.0.0'
if not platform.is_file():raise SystemExit('Install SDK Platform 35 and set ANDROID_SDK_ROOT.')
def tool(name):return str(tools/(name+('.exe' if os.name=='nt' else '')))
def run(args):subprocess.run([str(x) for x in args],check=True)
java='java';javac='javac';keytool='keytool'
if os.environ.get('JAVA_HOME'):
 java=str(Path(os.environ['JAVA_HOME'])/'bin/java');javac=str(Path(os.environ['JAVA_HOME'])/'bin/javac');keytool=str(Path(os.environ['JAVA_HOME'])/'bin/keytool')
build=ROOT/'build-local'
if build.exists():shutil.rmtree(build)
(build/'classes').mkdir(parents=True);(build/'dex').mkdir();(ROOT/'signing').mkdir(exist_ok=True)
sources=list((ROOT/'app/src/main/java').rglob('*.java'))
run([javac,'-source','8','-target','8','-encoding','UTF-8','-classpath',platform,'-d',build/'classes',*sources])
run([java,'-cp',tools/'lib/d8.jar','com.android.tools.r8.D8','--lib',platform,'--min-api','26','--output',build/'dex',*list((build/'classes').rglob('*.class'))])
run([tool('aapt2'),'link','-o',build/'unsigned.apk','--manifest',ROOT/'app/src/main/AndroidManifest.xml','-A',ROOT/'app/src/main/assets','-I',platform,'--min-sdk-version','26','--target-sdk-version','35'])
with zipfile.ZipFile(build/'unsigned.apk','a',zipfile.ZIP_DEFLATED) as z:
 for p in (build/'dex').glob('*.dex'):z.write(p,p.name)
password=ROOT/'signing/password.txt';key=ROOT/'signing/medledger.p12'
if not key.exists():
 if not password.exists():password.write_text(secrets.token_urlsafe(32))
 run([keytool,'-genkeypair','-alias','medledger','-keyalg','RSA','-keysize','3072','-validity','10000','-keystore',key,'-storetype','PKCS12','-storepass:file',password,'-keypass:file',password,'-dname','CN=MedLedger Local Companion','-noprompt'])
if not password.exists():raise SystemExit('Signing password missing. Restore your signing backup.')
run([tool('zipalign'),'-f','4',build/'unsigned.apk',build/'aligned.apk'])
out=ROOT/'MedLedger-Android.apk'
run([java,'-jar',tools/'lib/apksigner.jar','sign','--ks',key,'--ks-key-alias','medledger','--ks-pass','file:'+str(password),'--out',out,build/'aligned.apk'])
run([java,'-jar',tools/'lib/apksigner.jar','verify','--verbose',out])
print(out)
