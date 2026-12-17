'use strict';
const XLSX=require('xlsx');
function expiryDate(value,date1904=false){
 if(typeof value==='number'){const d=XLSX.SSF.parse_date_code(value,{date1904});if(!d||d.y<1900||d.y>9999)return String(value);return `${d.y}-${String(d.m).padStart(2,'0')}-${String(d.d).padStart(2,'0')}`;}
 const v=String(value??'').trim();
 if(/^\d{4}-\d{2}-\d{2}$/.test(v))return v;
 let m=v.match(/^(\d{1,2})[\/-](\d{1,2})[\/-](\d{4})$/);
 if(m){const day=Number(m[1]),month=Number(m[2]),year=Number(m[3]);const d=new Date(Date.UTC(year,month-1,day));return d.getUTCFullYear()===year&&d.getUTCMonth()+1===month&&d.getUTCDate()===day?`${year}-${String(month).padStart(2,'0')}-${String(day).padStart(2,'0')}`:v;}
 m=v.match(/^(\d{1,2})[\/-](\d{4})$/)||v.match(/^(\d{4})[\/-](\d{1,2})$/);
 if(!m)return v;
 const year=m[1].length===4?Number(m[1]):Number(m[2]),month=m[1].length===4?Number(m[2]):Number(m[1]);
 if(month<1||month>12)return v;
 return `${year}-${String(month).padStart(2,'0')}-${String(new Date(Date.UTC(year,month,0)).getUTCDate()).padStart(2,'0')}`;
}
function stockNumber(value){const v=String(value??'').trim();if(!v)return 0;if(!/^(?:\d+|\d{1,3}(?:,\d{3})+)$/.test(v))return NaN;return Number(v.replaceAll(',',''));}
function validBatch(value){const v=String(value??'').trim();return !!v&&!/^([x*?-])\1{2,}$/i.test(v)&&!(/^(unknown|none|n\/?a|placeholder|tbd)$/i.test(v));}
module.exports={expiryDate,stockNumber,validBatch};
