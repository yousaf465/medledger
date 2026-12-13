const fs=require('node:fs');const path=require('node:path');
const target=path.join(__dirname,'service');fs.mkdirSync(target,{recursive:true});
for(const name of ['worker.cjs','accounts-session.cjs','accounts-native.cjs','medical.cjs','medical-files.cjs','appearance.cjs','store.cjs','model.cjs','replication.cjs','central-core.cjs','central-client.cjs','corrections.cjs','sync.cjs','folder-backup.cjs'])fs.copyFileSync(name==='worker.cjs'?path.join(__dirname,name):path.join(__dirname,'..',name),path.join(target,name));
console.log('Prepared private desktop service');
