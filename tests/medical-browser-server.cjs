const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const {createApp}=require('../web/server.cjs');
const dataDir=fs.mkdtempSync(path.join(os.tmpdir(),'medledger-browser-')),password=crypto.randomBytes(24).toString('hex');
const app=createApp({password,dataDir});
app.accounts.edit(app.accounts.public(app.accounts.byName('admin')),{id:app.accounts.byName('admin').id,name:'Dr Test Clinician',role:'admin'});
for(let i=0;i<8;i++)app.store.save('employee',{name:'Demo Employee '+(i+1),clock:'00'+(i+1),department:i%2?'Food and Beverage':'Housekeeping'});
app.server.listen(0,'127.0.0.1',()=>process.stdout.write(JSON.stringify({url:'http://127.0.0.1:'+app.server.address().port,password})+'\n'));
process.on('SIGTERM',()=>app.close().then(()=>{fs.rmSync(dataDir,{recursive:true,force:true});process.exit(0)}));
