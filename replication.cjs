const clone=x=>JSON.parse(JSON.stringify(x));
const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const uuid=x=>typeof x==='string'&&/^[a-f0-9-]{36}$/.test(x);
const fields={employees:['name','clock','department'],medicines:['name','strength','batch','expiry','unit','minimum'],settings:['hotel','width']};
function diff(before,after){const out={add:{},patch:[],stock:[],append:{}};
 for(const table of ['employees','medicines']){const old=new Map(before[table].map(r=>[r.id,r]));out.add[table]=[];for(const r of after[table]){const b=old.get(r.id);if(!b){out.add[table].push(r);continue;}for(const f of fields[table])if(!same(b[f],r[f]))out.patch.push({table,id:r.id,field:f,before:b[f],after:r[f]});if(table==='medicines'&&b.stock!==r.stock)out.stock.push({id:r.id,delta:r.stock-b.stock});}}
 for(const f of fields.settings)if(!same(before.settings[f],after.settings[f]))out.patch.push({table:'settings',id:'settings',field:f,before:before.settings[f],after:after.settings[f]});
 for(const table of ['issues','movements','activity','medical']){const old=new Set((before[table]||[]).map(r=>r.id));out.append[table]=(after[table]||[]).filter(r=>!old.has(r.id));}return out;
}
function checkEvent(e,group){if(!e||e.v!==1||e.group!==group||!uuid(e.id)||!uuid(e.device)||!Number.isSafeInteger(e.n)||e.n<1||!Array.isArray(e.parents)||e.parents.length>128||!e.parents.every(uuid)||new Set(e.parents).size!==e.parents.length||typeof e.deviceName!=='string'||e.deviceName.length>160||typeof e.action!=='string'||!Number.isFinite(Date.parse(e.at)))throw Error('Invalid sync event.');
 const d=e.delta;if(!d||!Array.isArray(d.patch)||!Array.isArray(d.stock)||!d.add||!d.append||!Array.isArray(e.resolved)||!e.resolved.every(x=>typeof x==='string'&&x.length<500))throw Error('Invalid sync changes.');
 for(const t of ['employees','medicines'])if(!Array.isArray(d.add[t]))throw Error('Invalid additions.');
 for(const t of ['issues','movements','activity','medical'])if(!(t==='medical'&&d.append[t]===undefined)&&!Array.isArray(d.append[t]))throw Error('Invalid history.');
 for(const p of d.patch)if(!fields[p.table]?.includes(p.field)||typeof p.id!=='string'||!['string','number'].includes(typeof p.before)||!['string','number'].includes(typeof p.after))throw Error('Invalid field change.');
 for(const p of d.stock)if(typeof p.id!=='string'||!Number.isSafeInteger(p.delta)||!p.delta||Math.abs(p.delta)>200000000)throw Error('Invalid stock change.');
}
function replay(base,events,group,validate){const state=clone(base);state.syncEnabled=true;state.activity ||= [];state.medical ||= [];const applied=new Map(),ancestors=new Map(),conflicts=[],resolved=new Set(),writers=new Map(),stockWriters=new Map();
 const sorted=[...events].sort((a,b)=>a.n-b.n||(a.id<b.id?-1:a.id>b.id?1:0));
 const pending=[];
 for(const e of sorted){checkEvent(e,group);if(e.parents.some(p=>!applied.has(p))){pending.push(e.id);continue;}
  if(e.n!==1+Math.max(0,...e.parents.map(p=>applied.get(p).n)))throw Error('Invalid sync causal sequence.');
  const known=new Set();for(const p of e.parents){known.add(p);for(const a of ancestors.get(p))known.add(a);}ancestors.set(e.id,known);
  for(const t of ['employees','medicines'])for(const row of e.delta.add[t]){if(state[t].some(r=>r.id===row.id))throw Error('Duplicate sync record ID.');state[t].push(clone(row));}
  for(const p of e.delta.patch){const row=p.table==='settings'?state.settings:state[p.table].find(r=>r.id===p.id);if(!row)throw Error('Missing changed record.');const key=p.table+':'+p.id+':'+p.field;const last=writers.get(key);if(last&&!known.has(last)&&!same(row[p.field],p.after)){
    conflicts.push({id:'field:'+last+':'+e.id+':'+key,kind:'field',table:p.table,record:p.id,field:p.field,current:row[p.field],proposed:p.after,label:row.name||'Clinic settings',device:e.deviceName,at:e.at});
   }else row[p.field]=p.after;
   // Keep every competing writer in causality through the event graph.
   if(!last||known.has(last)||same(row[p.field],p.after))writers.set(key,e.id);
  }
  for(const p of e.delta.stock){const row=state.medicines.find(r=>r.id===p.id);if(!row)throw Error('Missing stock batch.');const prior=stockWriters.get(p.id)||[];for(const old of prior)if(!known.has(old.id)&&(e.action==='editMedicine'||old.action==='editMedicine'))conflicts.push({id:'count:'+old.id+':'+e.id+':'+p.id,kind:'count',record:p.id,label:row.name+' · '+row.batch,device:e.deviceName,at:e.at,current:'Concurrent stock count / movement',proposed:'Verify physical stock and correct Inventory before acknowledging.'});row.stock+=p.delta;prior.push(e);stockWriters.set(p.id,prior);}
  for(const t of ['issues','movements','activity','medical']){const ids=new Set(state[t].map(r=>r.id));for(const r of (e.delta.append[t]||[])){if(ids.has(r.id))throw Error('Duplicate history ID.');ids.add(r.id);}state[t].unshift(...clone((e.delta.append[t]||[])));}
  for(const id of e.resolved)resolved.add(id);applied.set(e.id,e);
 }
 state.syncConflicts=conflicts.filter(c=>!resolved.has(c.id));
 for(const m of state.medicines)if(m.stock<0)state.syncConflicts.push({id:'shortage:'+m.id,kind:'shortage',label:m.name+' · '+m.batch,current:m.stock,proposed:'Count physical stock; correct Inventory with a reason.'});
 const clocks=new Map();for(const e of state.employees){const k=e.clock.toLowerCase();if(clocks.has(k))state.syncConflicts.push({id:'duplicate:'+e.id,kind:'duplicate',label:e.name+' · '+e.clock,current:'Duplicate Clock ID',proposed:'Correct the employee Clock ID; receipts retain their original employee.'});clocks.set(k,e.id);}
 const batches=new Map();for(const m of state.medicines){const k=[m.name,m.strength,m.batch,m.expiry,m.unit].map(x=>x.toLowerCase()).join('|');if(batches.has(k)&&m.stock>0&&batches.get(k).stock>0)state.syncConflicts.push({id:'batch:'+m.id,kind:'duplicate',label:m.name+' · '+m.batch,current:'Two separate stock records for the same batch',proposed:'Check for duplicate opening stock. Correct quantities in Inventory with a reason.'});batches.set(k,m);}
 validate(state);return {state,pending,applied};
}

module.exports={diff,replay,checkEvent};
