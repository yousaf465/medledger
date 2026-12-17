const {test}=require('node:test'),assert=require('node:assert/strict'),XLSX=require('xlsx');
const {expiryDate,stockNumber,validBatch}=require('./medicine-import.cjs');
test('Excel formatted stock retains its integer value',()=>{
 const sheet=XLSX.utils.aoa_to_sheet([['Opening stock'],[1000],[1500]]);sheet.A2.z='#,##0';sheet.A3.z='#,##0';
 const formatted=XLSX.utils.sheet_to_json(sheet,{header:1,raw:false,defval:''}),raw=XLSX.utils.sheet_to_json(sheet,{header:1,raw:true,defval:''});
 assert.equal(formatted[1][0],'1,000');assert.equal(raw[1][0],1000);
 assert.equal(stockNumber(formatted[1][0]),1000);assert.equal(stockNumber(formatted[2][0]),1500);
 assert(Number.isNaN(stockNumber('1,5OO')));assert.equal(stockNumber(''),0);
});
test('Expiry dates from the supplied workbook formats are normalized without guessing blanks',()=>{
 assert.equal(expiryDate('7-2028'),'2028-07-31');assert.equal(expiryDate('2-2028'),'2028-02-29');assert.equal(expiryDate('16-3-2028'),'2028-03-16');assert.equal(expiryDate('23-12-2030'),'2030-12-23');assert.equal(expiryDate(''),'');assert.equal(expiryDate('32-12-2030'),'32-12-2030');
});

test('Excel date serials and unknown batch placeholders are handled explicitly',()=>{assert.equal(expiryDate(47908),'2031-03-01');assert.equal(expiryDate(47908,true),'2035-03-02');assert(!validBatch('xxxxxxxx'));assert(!validBatch('N/A'));assert(validBatch('B001'));assert(validBatch(6132));});
