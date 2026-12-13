const {test}=require('node:test');const assert=require('node:assert/strict');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');const {LedgerStore}=require('./store.cjs');
function fixture(){const dir=fs.mkdtempSync(path.join(os.tmpdir(),'medledger-test-'));const store=new LedgerStore(dir);return {dir,store,close:()=>{store.close();fs.rmSync(dir,{recursive:true,force:true})}}}
function seed(s){s.save('employee',{name:'Test Employee',clock:'00017',department:'Housekeeping'});s.save('medicine',{name:'Test Medicine',batch:'B1',expiry:'2099-01-01',unit:'tablets',strength:'500 mg',stock:20,minimum:5,staff:'Receiver'});const v=s.read();return {employee:v.employees[0].id,staff:'Dispenser',items:[{id:v.medicines[0].id,quantity:3,instructions:'Test directions'}]}}
test('Disease or symptom is stored on a slip and survives backup restore',()=>{const f=fixture();try{const req=seed(f.store);const receipt=f.store.save('issue',{...req,condition:'  Sore throat  '}).receipt;assert.equal(receipt.condition,'Sore throat');const file=path.join(f.dir,'condition-backup.json');f.store.backupTo(file);const backup=f.store.parseBackup(file);assert.equal(backup.issues[0].condition,'Sore throat');}finally{f.close()}});
test('Issue medicine, immutable slip and data survive close and reopen',()=>{const f=fixture();const req=seed(f.store);const r=f.store.save('issue',req);assert.equal(r.state.medicines[0].stock,17);assert.equal(r.receipt.employee.clock,'00017');assert.equal(r.receipt.staff,'Dispenser');assert.equal(r.receipt.number,'RX-00001');f.store.close();f.store=new LedgerStore(f.dir);assert.equal(f.store.read().medicines[0].stock,17);assert.equal(f.store.read().issues.length,1);f.store.close();fs.rmSync(f.dir,{recursive:true,force:true})});
test('Insufficient, fractional and duplicate batch issues leave stock unchanged',()=>{const f=fixture();const req=seed(f.store);for(const items of [[{...req.items[0],quantity:21}],[{...req.items[0],quantity:1.5}],[req.items[0],req.items[0]]]){assert.throws(()=>f.store.save('issue',{...req,items}));assert.equal(f.store.read().medicines[0].stock,20);assert.equal(f.store.read().issues.length,0)}f.close()});
test('Expired medicine rejected and multi-item issue is atomic',()=>{const f=fixture();const req=seed(f.store);f.store.save('medicine',{name:'Expired Test',batch:'OLD',expiry:'2020-01-01',unit:'tablets',strength:'',stock:5,minimum:0,staff:'Receiver'});const expired=f.store.read().medicines[1];assert.throws(()=>f.store.save('issue',{...req,items:[...req.items,{id:expired.id,quantity:1,instructions:''}]}),/expired/);assert.equal(f.store.read().medicines[0].stock,20);f.close()});
test('Backup restore retains old data in recovery backup; corrupt backups rejected',()=>{const f=fixture();const req=seed(f.store);const file=path.join(f.dir,'export.json');f.store.backupTo(file);f.store.save('issue',req);f.store.restore(f.store.parseBackup(file));assert.equal(f.store.read().issues.length,0);const before=fs.readdirSync(path.join(f.dir,'backups')).find(x=>x.startsWith('before-restore'));const old=JSON.parse(fs.readFileSync(path.join(f.dir,'backups',before)));assert.equal(old.state.issues.length,1);const b=JSON.parse(fs.readFileSync(file));b.state.medicines[0].stock=-2;fs.writeFileSync(file,JSON.stringify(b));assert.throws(()=>f.store.parseBackup(file));assert.equal(f.store.read().medicines[0].stock,20);f.close()});
test('Duplicate clock IDs and impossible dates rejected; restock recorded',()=>{const f=fixture();seed(f.store);assert.throws(()=>f.store.save('employee',{name:'Second person',clock:'00017',department:''}));assert.throws(()=>f.store.save('medicine',{name:'Bad',batch:'B2',expiry:'2026-02-31',unit:'tablets',strength:'',stock:2,minimum:0,staff:'Tester'}));const m=f.store.read().medicines[0];f.store.save('restock',{id:m.id,quantity:7,staff:'Storekeeper'});assert.equal(f.store.read().medicines[0].stock,27);assert.equal(f.store.read().movements[0].staff,'Storekeeper');f.close()});

test('Corrections retain receipt snapshots, record the operator and stock adjustment once, and reject stale edits',()=>{
 const f=fixture();
 try{
  const req=seed(f.store),receipt=f.store.save('issue',req).receipt;
  const current=f.store.read(),employee=current.employees[0],medicine=current.medicines[0];
  const context={operator:'Shift Nurse',source:'Android',device:'Ward mobile 7',account:''};
  const data={...employee,original:employee,name:'Corrected Employee',clock:'00100',reason:'HR correction'};
  f.store.save('editEmployee',data,'retry-1',context);
  f.store.save('editEmployee',data,'retry-1',context);
  let state=f.store.read();
  assert.equal(state.employees[0].id,receipt.employee.id);
  assert.equal(state.issues[0].employee.clock,'00017');
  assert.equal(state.activity.filter(x=>x.action==='Correct employee').length,1);
  assert.equal(state.activity[0].device,'Ward mobile 7');
  assert.equal(state.activity[0].operator,'Shift Nurse');
  assert.deepEqual(state.activity[0].changes.find(x=>x.field==='clock'),{field:'clock',before:'00017',after:'00100'});
  assert.throws(()=>f.store.save('editEmployee',data),/changed/);
  f.store.save('editMedicine',{...medicine,original:medicine,name:'Correct name',stock:'15',reason:'Count verified'},null,context);
  state=f.store.read();assert.equal(state.movements[0].type,'Adjusted');assert.equal(state.movements[0].quantity,-2);assert.equal(state.issues[0].items[0].name,medicine.name);
  assert.throws(()=>f.store.save('editMedicine',{...medicine,original:medicine,stock:20,reason:'stale'}),/changed/);
  const backup=path.join(f.dir,'copy.json');f.store.backupTo(backup);assert.deepEqual(f.store.parseBackup(backup).activity,state.activity);
  const legacy=f.store.read();delete legacy.activity;f.store.restore(legacy);assert.deepEqual(f.store.read().activity,[]);
 }finally{f.close();}
});
test('A server-paired Windows clinic can choose a separate backup folder',()=>{const root=fs.mkdtempSync(path.join(os.tmpdir(),'medledger-drive-'));const store=new (require('./store.cjs').LedgerStore)(path.join(root,'clinic'));try{const destination=path.join(root,'Drive');fs.mkdirSync(destination);const backup=new (require('./folder-backup.cjs').FolderBackup)(store,path.join(root,'clinic'));store.sync.setConfig({mode:'central',group:crypto.randomUUID(),directory:undefined});const status=backup.choose(destination);assert.equal(status.error,'');assert.equal(fs.readdirSync(destination).length,1);backup.close();}finally{store.close();fs.rmSync(root,{recursive:true,force:true});}});
