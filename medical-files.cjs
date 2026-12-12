const crypto=require('node:crypto');
const {MAX_FILE}=require('./medical.cjs');
function validateFile(file) {
 if(!file||typeof file.data!=='string'||file.data.length>Math.ceil(MAX_FILE/3)*4||(file.data.length%4!==0||!/^[A-Za-z0-9+/]*={0,2}$/.test(file.data)))throw Error('Invalid scan. Use a PDF, JPEG or PNG up to 5 MB.');
 const bytes=Buffer.from(file.data,'base64');
 if(bytes.length<4||bytes.length>MAX_FILE||bytes.length!==file.size||bytes.toString('base64')!==file.data||crypto.createHash('sha256').update(bytes).digest('hex')!==file.hash)throw Error('The scan failed its integrity check.');
 const ok=file.mime==='application/pdf'?bytes.subarray(0,5).toString()==='%PDF-':file.mime==='image/png'?bytes.subarray(0,8).toString('hex')==='89504e470d0a1a0a':file.mime==='image/jpeg'?bytes[0]===255&&bytes[1]===216&&bytes[2]===255:false;
 if(!ok)throw Error('The file content does not match a PDF, JPEG or PNG.');
 return {hash:file.hash,mime:file.mime,size:bytes.length,data:file.data};
}
class MedicalFiles {
 constructor(db){this.db=db;db.exec('CREATE TABLE IF NOT EXISTS medical_files (hash TEXT PRIMARY KEY,payload TEXT NOT NULL,uploaded INTEGER NOT NULL DEFAULT 0)');}
 put(file,uploaded=false){const f=validateFile(file);this.db.prepare('INSERT INTO medical_files VALUES(?,?,?) ON CONFLICT(hash) DO UPDATE SET uploaded=MAX(uploaded,excluded.uploaded)').run(f.hash,JSON.stringify(f),uploaded?1:0);return {ok:true};}
 get(hash){if(!/^[a-f0-9]{64}$/.test(hash))throw Error('Invalid scan identifier.');const r=this.db.prepare('SELECT payload FROM medical_files WHERE hash=?').get(hash);if(!r)throw Error('Scan is not downloaded yet. Reconnect and synchronize.');return JSON.parse(r.payload);}
 has(hash){return !!this.db.prepare('SELECT 1 FROM medical_files WHERE hash=?').get(hash);}
 mark(hash){this.db.prepare('UPDATE medical_files SET uploaded=1 WHERE hash=?').run(hash);}
 pending(state){const refs=new Set((state.medical||[]).filter(r=>r.kind==='lab'&&r.file).map(r=>r.file.hash));return this.db.prepare('SELECT hash FROM medical_files WHERE uploaded=0').all().filter(r=>refs.has(r.hash)).map(r=>r.hash);}
 referenced(state){return [...new Set((state.medical||[]).filter(r=>r.kind==='lab'&&r.file).map(r=>r.file.hash))];}
 export(state){return this.referenced(state).filter(h=>this.has(h)).map(h=>this.get(h));}
}
module.exports={MedicalFiles,validateFile};
