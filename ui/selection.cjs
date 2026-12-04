const normalize = value => String(value ?? '').trim().toLowerCase();
function pick(rows, query, exact, searchable) {
 const q=normalize(query);if(!q)return '';
 const precise=rows.filter(r=>exact(r).some(v=>normalize(v)===q));
 if(precise.length)return precise.length===1?precise[0].id:'';
 const matches=rows.filter(r=>normalize(searchable(r)).includes(q));
 return matches.length===1?matches[0].id:'';
}
const employeeSelection=(rows,q)=>pick(rows,q,r=>[r.clock],r=>r.name+' '+r.clock);
const medicineSelection=(rows,q)=>pick(rows,q,r=>[r.name],r=>r.name);
module.exports={employeeSelection,medicineSelection};
