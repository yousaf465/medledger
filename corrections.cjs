const crypto = require('node:crypto');

const fields = {
  editEmployee: ['name', 'clock', 'department'],
  editMedicine: ['name', 'strength', 'batch', 'expiry', 'unit', 'stock', 'minimum']
};
function correct(state, action, input, staff, at) {
  const employee = action === 'editEmployee';
  const record = (employee ? state.employees : state.medicines).find(row => row.id === input.id);
  if (!record) throw Error('Record no longer exists. Refresh the list.');
  if (!input.reason?.trim() || input.reason.length > 300) throw Error('Enter a correction reason (up to 300 characters).');
  const changes = [];
  for (const key of fields[action]) {
    if (input.original?.[key] !== record[key]) throw Error('This record changed. Reopen it and check the latest values.');
    let value = input[key];
    if (['stock','minimum'].includes(key)) {
      if (!/^\d+$/.test(String(value)) || Number(value)>100000000) throw Error('Stock and reorder level must be whole numbers from 0 to 100,000,000.');
      value = Number(value);
    } else {
      if (typeof value !== 'string' || value.length > 300) throw Error('Invalid field: '+key);
      value = value.trim();
      if (!value && !['department','strength'].includes(key)) throw Error('Enter '+key+'.');
    }
    if (value !== record[key]) changes.push({field:key,before:record[key],after:value});
  }
  if (!changes.length) throw Error('Change at least one field before saving.');
  for (const change of changes) record[change.field] = change.after;
  const stock = changes.find(change => change.field === 'stock');
  if (stock) state.movements.unshift({id:crypto.randomUUID(),at,type:'Adjusted',medicine:record.name,batch:record.batch,quantity:stock.after-stock.before,staff,reference:input.reason.trim()});
  return changes;
}

const actionNames = {editEmployee:'Correct employee',editMedicine:'Correct medicine',employee:'Add employee',medicine:'Add medicine batch',issue:'Issue medicine',restock:'Receive stock',importEmployees:'Import employees',importMedicines:'Import medicine batches',settings:'Update settings'};
function event(state,action,data,context,changes,receipt,at,id) {
  let target = data.name || '';
  if(action==='issue') target = receipt.number+' · '+receipt.employee.name+' · '+receipt.employee.clock;
  if(action==='employee'||action==='editEmployee') target = data.name+' · '+data.clock;
  if(action==='medicine'||action==='editMedicine') target = data.name+' · '+data.batch;
  if(action==='restock') {const m=state.medicines.find(m=>m.id===data.id);target=m.name+' · '+m.batch+' · +'+data.quantity;}
  if(action==='importEmployees') target = data.rows.length+' rows · '+data.mode+' existing';
  if(action==='importMedicines') target = data.count+' rows · '+data.added+' added · '+data.skipped+' existing skipped';
  if(action==='settings') target=data.hotel;
  return {id:crypto.randomUUID(),at,action:actionNames[action],recordId:data.id||receipt?.id||id,target,operator:context.operator,source:context.source,device:context.device,account:context.account||'',reason:data.reason||'',changes};
}
module.exports={correct,event};
