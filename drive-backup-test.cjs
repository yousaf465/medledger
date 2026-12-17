const {test}=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const {DatabaseSync}=require('node:sqlite'),{LedgerStore}=require('./store.cjs'),{DriveBackup}=require('./drive-backup.cjs');

test('Google Drive upload takes a consistent full SQLite snapshot, records success and retries failures',async()=>{
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'medledger-drive-full-')),store=new LedgerStore(dir),config=path.join(dir,'rclone.conf');fs.writeFileSync(config,'[encrypted]\ntype = crypt\n',{mode:0o600});
 const calls=[];let fail=false;
 const drive=new DriveBackup(store.db,dir,{schedule:false,config,remote:'encrypted:Clinic',execute:async(_binary,args)=>{
  assert.deepEqual(args.slice(0,5),['copyto','--config',config,'--immutable','--retries']);const file=args.at(-2),destination=args.at(-1);assert.match(destination,/^encrypted:Clinic\/MedLedger-full-.*\.sqlite$/);
  const snapshot=new DatabaseSync(file,{readOnly:true});try{assert.equal(snapshot.prepare('SELECT name FROM sqlite_master WHERE name=?').get('accounts')?.name,'accounts');assert.equal(JSON.parse(snapshot.prepare('SELECT payload FROM ledger WHERE id=1').get().payload).employees.length,1);assert.equal(snapshot.prepare('SELECT count(*) AS n FROM sync_devices').get().n,1);}finally{snapshot.close();}
  calls.push(destination);if(fail)throw Error('Simulated connection failure');
 }});
 try{
  const plain=new DriveBackup(store.db,dir,{schedule:false,config,remote:'plain:Clinic'});assert.equal(plain.status().configured,false);assert.throws(()=>plain.start(),/encrypted rclone/);await plain.close();
  store.db.exec('CREATE TABLE accounts (id TEXT)');store.db.exec('CREATE TABLE sync_devices (device TEXT)');store.db.prepare('INSERT INTO sync_devices VALUES (?)').run('android');store.save('employee',{name:'Alice',clock:'1',department:'Kitchen'});
  assert(drive.start());assert.equal(drive.start(),false);await drive.task;assert.equal(drive.status().running,false);assert.equal(drive.status().lastError,'');assert(drive.status().lastSuccess);assert.equal(calls.length,1);
  assert.equal(fs.readdirSync(dir).filter(n=>n.startsWith('drive-tmp-')).length,0);
  fail=true;drive.start();await drive.task;assert.match(drive.status().lastError,/connection failure/);assert.equal(drive.status().lastSuccess.length>0,true);
  const reopened=new DriveBackup(store.db,dir,{schedule:false,config,remote:'encrypted:Clinic'});assert.equal(reopened.status().lastSuccess,drive.status().lastSuccess);await reopened.close();
 }finally{await drive.close();store.close();fs.rmSync(dir,{recursive:true,force:true});}
});

test('Medicine import is atomic, skips existing batches and records only new opening stock',()=>{
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'medledger-meds-')),store=new LedgerStore(dir);
 try{
  const existing={name:'Panadol',strength:'500 mg',batch:'A1',expiry:'2099-01-01',unit:'tablets',stock:10,minimum:2};
  store.save('importMedicines',{rows:[existing],staff:'Nurse'});let state=store.read();assert.equal(state.medicines.length,1);assert.equal(state.movements.length,1);assert.equal(state.movements[0].staff,'Nurse');
  assert.throws(()=>store.save('importMedicines',{rows:[{...existing,batch:'B2'}, {...existing,batch:'bad',expiry:'2026-02-31'}]}),/valid expiry/);
  assert.equal(store.read().medicines.length,1);
  store.save('importMedicines',{rows:[{...existing,name:'  PANADOL ',stock:999},{...existing,batch:'B2',stock:0}]});state=store.read();assert.equal(state.medicines.length,2);assert.equal(state.medicines[0].stock,10);assert.equal(state.movements.length,1);assert.match(state.activity[0].target,/1 added · 1 existing skipped/);
  assert.throws(()=>store.save('importMedicines',{rows:[existing,{...existing,name:'panadol'}]}),/Duplicate medicine/);
 }finally{store.close();fs.rmSync(dir,{recursive:true,force:true});}
});
