// Run on Windows after npm ci and npm run build.
const fs=require('node:fs');const path=require('node:path');
if(process.platform!=='win32')throw Error('Run this packaging script on Windows.');
const runtime=path.dirname(require('electron'));
const target=path.resolve('release','MedLedger-win-'+process.arch);
if(fs.existsSync(target))throw Error('Output already exists. Rename or remove the previous release folder first: '+target);
fs.cpSync(runtime,target,{recursive:true});
fs.renameSync(path.join(target,'electron.exe'),path.join(target,'MedLedger.exe'));
const dest=path.join(target,'resources','app');fs.mkdirSync(dest,{recursive:true});
for(const name of ['medical.cjs','medical-files.cjs','accounts-session.cjs','accounts-native.cjs','main.cjs','appearance.cjs','preload.cjs','store.cjs','model.cjs','replication.cjs','central-core.cjs','central-client.cjs','corrections.cjs','sync.cjs','folder-backup.cjs','lan-bundle.cjs','package.json'])fs.copyFileSync(name,path.join(dest,name));
fs.cpSync('dist',path.join(dest,'dist'),{recursive:true});
fs.copyFileSync('README.txt',path.join(target,'START-HERE.txt'));fs.copyFileSync('SETUP-ANDROID-AND-DRIVE.md',path.join(target,'SETUP-ANDROID-AND-DRIVE.md'));if(fs.existsSync('lan-bundle.cjs.LEGAL.txt'))fs.copyFileSync('lan-bundle.cjs.LEGAL.txt',path.join(dest,'lan-bundle.cjs.LEGAL.txt'));
for(const name of ['react','react-dom','lucide-react','xlsx']){
 const license=path.join('node_modules',name,'LICENSE');
 if(fs.existsSync(license))fs.copyFileSync(license,path.join(target,name+'-LICENSE.txt'));
}
console.log('Ready: '+path.join(target,'MedLedger.exe'));

for(const name of ['GOOGLE-DRIVE-BACKUP.md','MEDICAL-SETUP.md','UPDATE-1.2.md','OFFLINE-SYNC-SETUP.md','APPEARANCE.md','UPDATE-1.6.md','REALTIME-SYNC-SETUP.md','SHARED-ACCOUNTS-SETUP.md','Employee-Import-Template.xlsx'])fs.copyFileSync(name,path.join(target,name));
