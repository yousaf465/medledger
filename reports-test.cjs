const {test}=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path');
const {range,report,day}=require('./reports.cjs'),{LedgerStore}=require('./store.cjs'),XLSX=require('xlsx');
test('Pakistan midnight, Monday weeks, leap months and invalid ranges',()=>{
 assert.equal(day('2026-11-17T19:00:00Z'),'2026-11-18');assert.equal(day('2026-11-17T18:59:59Z'),'2026-11-17');
 assert.deepEqual(range('weekly','2026-11-22'),{from:'2026-11-16',to:'2026-11-22'});assert.deepEqual(range('monthly','2024-02-15'),{from:'2024-02-01',to:'2024-02-29'});
 assert.throws(()=>range('daily','2026-02-30'));assert.throws(()=>report({issues:[]},{from:'2026-12-01',to:'2026-11-01'}));
});
test('Complete reports beyond 30 slips, pagination, zero days and separate units',()=>{
 const rows=Array.from({length:65},(_,i)=>({id:String(i),number:'RX-'+i,at:'2026-11-17T20:00:00Z',employee:{id:'e',name:'Employee',clock:'001',department:'Kitchen'},staff:'Nurse',items:[{name:'Medicine',strength:'500 mg',unit:'tablets',quantity:2},{name:'Medicine',strength:'500 mg',unit:'bottles',quantity:1}]}));
 rows.push({...rows[0],id:'old',at:'2026-11-17T18:59:59Z'});const state={issues:rows};
 const r=report(state,{from:'2026-11-18',to:'2026-11-19',group:'daily'});assert.equal(r.total,65);assert.equal(r.rows.length,50);assert.equal(r.employees,1);assert.deepEqual(r.buckets.map(x=>x.issues),[65,0]);assert.deepEqual(r.medicines.map(x=>x.quantity),[130,65]);
 assert.equal(report(state,{from:r.from,to:r.to,offset:50}).rows.length,15);assert.equal(report(state,{from:r.from,to:r.to,query:'none'}).total,0);
 assert.equal(report(state,{from:r.from,to:r.to,query:'001'}).total,65);assert.equal(report(state,{from:r.from,to:r.to,group:'weekly'}).buckets[0].label,'2026-11-16');
});
test('Excel IDs preserve text and formatted leading zeros',()=>{
 const sheet=XLSX.utils.aoa_to_sheet([['Clock ID','Employee Name','Department'],['00123','Alice','Kitchen'],[42,'Bob','Rooms']]);sheet.A3.z='00000';const w=XLSX.utils.book_new();XLSX.utils.book_append_sheet(w,sheet,'Employees');const back=XLSX.read(XLSX.write(w,{type:'buffer',bookType:'xlsx'}));const rows=XLSX.utils.sheet_to_json(back.Sheets.Employees,{header:1,raw:false});assert.equal(rows[1][0],'00123');assert.equal(rows[2][0],'00042');
});
test('Employee import is atomic; skip/update preserves IDs and historic receipts',()=>{
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'medledger-import-'));const s=new LedgerStore(dir);try{
 s.save('employee',{name:'Original',clock:'001',department:'Old'});const id=s.read().employees[0].id;
 s.save('medicine',{name:'Test',strength:'',batch:'B1',expiry:'2099-01-01',unit:'tablets',stock:10,minimum:0});
 s.save('issue',{employee:id,staff:'Tester',items:[{id:s.read().medicines[0].id,quantity:1,instructions:''}]});
 const rows=[{name:'Changed',clock:'001',department:'New'},{name:'Added',clock:'002',department:''}];
 s.save('importEmployees',{rows,mode:'skip'});assert.equal(s.read().employees[0].name,'Original');assert.equal(s.read().employees.length,2);
 s.save('importEmployees',{rows,mode:'update'});assert.equal(s.read().employees[0].id,id);assert.equal(s.read().employees[0].name,'Changed');assert.equal(s.read().issues[0].employee.name,'Original');
 const before=JSON.stringify(s.read());assert.throws(()=>s.save('importEmployees',{rows:[{name:'Valid',clock:'003',department:''},{name:'',clock:'004',department:''}],mode:'skip'}));assert.equal(JSON.stringify(s.read()),before);
 assert.throws(()=>s.save('importEmployees',{rows:[rows[0],rows[0]],mode:'skip'}),/Duplicate/);assert.equal(JSON.stringify(s.read()),before);
 }finally{s.close();fs.rmSync(dir,{recursive:true,force:true})}
});
