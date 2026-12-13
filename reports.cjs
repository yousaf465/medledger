// Shared desktop / Android reporting. All calendar boundaries are Pakistan time.
const day = at => new Intl.DateTimeFormat('en-CA',{timeZone:'Asia/Karachi',year:'numeric',month:'2-digit',day:'2-digit'}).format(new Date(at));
function validDate(v){return typeof v==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(v)&&Number.isFinite(Date.parse(v))&&new Date(v).toISOString().slice(0,10)===v;}
function shift(v,n){const d=new Date(v+'T00:00:00Z');d.setUTCDate(d.getUTCDate()+n);return d.toISOString().slice(0,10);}
function bucket(v,group){if(group==='monthly')return v.slice(0,7);if(group==='weekly'){const n=new Date(v+'T00:00:00Z').getUTCDay();return shift(v,-((n+6)%7));}return v;}
function range(period,anchor=day(new Date())){if(!validDate(anchor))throw Error('Enter a valid date.');if(period==='daily')return {from:anchor,to:anchor};if(period==='weekly'){const from=bucket(anchor,'weekly');return {from,to:shift(from,6)};}if(period==='monthly'){const d=new Date(anchor+'T00:00:00Z');return {from:anchor.slice(0,7)+'-01',to:new Date(Date.UTC(d.getUTCFullYear(),d.getUTCMonth()+1,0)).toISOString().slice(0,10)};}throw Error('Choose daily, weekly or monthly.');}
function report(state,options={}){
 const {from,to,group='daily',query=''}=options;
 if(!validDate(from)||!validDate(to)||from>to)throw Error('Enter a valid date range.');
 if((Date.parse(to)-Date.parse(from))/86400000>3660)throw Error('Select a range of ten years or less.');
 if(!['daily','weekly','monthly'].includes(group))throw Error('Invalid grouping.');
 const q=String(query).trim().toLowerCase();
 const rows=state.issues.filter(r=>{const d=day(r.at);return d>=from&&d<=to&&(!q||[r.number,r.employee.name,r.employee.clock,r.employee.department,r.staff,r.condition,...r.items.map(m=>m.name+' '+m.strength)].join(' ').toLowerCase().includes(q));}).sort((a,b)=>b.at.localeCompare(a.at));
 const buckets=new Map(),medicines=new Map(),employees=new Set();
 for(let d=from;d<=to;d=shift(d,1)){const k=bucket(d,group);if(!buckets.has(k))buckets.set(k,{label:k,issues:0,employees:new Set()});}
 for(const r of rows){employees.add(r.employee.id);const b=buckets.get(bucket(day(r.at),group));b.issues++;b.employees.add(r.employee.id);for(const m of r.items){const key=JSON.stringify([m.name.toLowerCase(),m.strength.toLowerCase(),m.unit.toLowerCase()]);const v=medicines.get(key)||{name:m.name,strength:m.strength,unit:m.unit,quantity:0};v.quantity+=m.quantity;medicines.set(key,v);}}
 const offset=Number(options.offset||0),limit=Number(options.limit||50);
 if(!Number.isInteger(offset)||offset<0||!Number.isInteger(limit)||limit<1||limit>500)throw Error('Invalid report page.');
 return {from,to,group,total:rows.length,employees:employees.size,offset,limit,rows:rows.slice(offset,offset+limit),buckets:[...buckets.values()].map(b=>({...b,employees:b.employees.size})),medicines:[...medicines.values()].sort((a,b)=>b.quantity-a.quantity)};
}
module.exports={day,shift,bucket,range,report};
