// The online SQLite backup includes accounts, device pairing, sync history and scans.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {backup}=require('node:sqlite'),{execFile}=require('node:child_process'),{promisify}=require('node:util');
const execute=promisify(execFile);

class DriveBackup {
 constructor(db,dir,options={}){
  this.db=db;this.dir=dir;this.remote=options.remote??process.env.MEDLEDGER_DRIVE_REMOTE??'';
  this.config=options.config??process.env.RCLONE_CONFIG??path.join(dir,'rclone.conf');
  this.binary=options.binary??'rclone';this.execute=options.execute??execute;
  this.statusFile=path.join(dir,'drive-backup-status.json');this.running=false;this.task=null;
  try{this.previous=JSON.parse(fs.readFileSync(this.statusFile,'utf8'));}catch{this.previous={};}
  // An interrupted upload must not be confused with a completed backup.
  for(const name of fs.readdirSync(dir).filter(n=>/^drive-tmp-[a-f0-9-]{36}$/.test(n)))fs.rmSync(path.join(dir,name),{recursive:true,force:true});
  if(options.schedule!==false){this.timer=setInterval(()=>this.due(),60*60*1000);this.timer.unref();this.initial=setTimeout(()=>this.due(),60*1000);this.initial.unref();}
 }
 configured(){
  const match=/^([a-zA-Z0-9_-]+):[^\r\n]+$/.exec(this.remote);if(!match||!fs.existsSync(this.config))return false;
  // Employee health information must never be uploaded to a plain Drive remote.
  try{const section=match[1].replace(/[.*+?^${}()|[\]\\]/g,'\\$&');return new RegExp('(?:^|\\n)\\['+section+'\\]\\s*\\n(?:(?!\\[[^\\]]+\\]).*\\n)*?\\s*type\\s*=\\s*crypt\\s*(?:\\r?\\n|$)','im').test(fs.readFileSync(this.config,'utf8'));}catch{return false;}
 }
 status(){return {configured:this.configured(),running:this.running,lastSuccess:this.previous.lastSuccess||'',lastFile:this.previous.lastFile||'',lastError:this.previous.lastError||''};}
 persist(){const temp=this.statusFile+'.tmp';fs.writeFileSync(temp,JSON.stringify(this.previous),{mode:0o600});fs.renameSync(temp,this.statusFile);}
 due(){if(this.configured()&&!this.running&&(!this.previous.lastSuccess||Date.now()-Date.parse(this.previous.lastSuccess)>24*60*60*1000))this.start();}
 start(){if(!this.configured())throw Error('Configure an encrypted rclone Google Drive remote and /data/rclone.conf on this server.');if(this.running)return false;
  this.running=true;this.task=this.upload().then(filename=>{this.previous={lastSuccess:new Date().toISOString(),lastFile:filename,lastError:''};this.persist();}).catch(e=>{this.previous={...this.previous,lastError:String(e.message||e).slice(0,300)};this.persist();}).finally(()=>{this.running=false;this.task=null;});return true;
 }
 async upload(){const folder=path.join(this.dir,'drive-tmp-'+crypto.randomUUID());fs.mkdirSync(folder,{mode:0o700});
  const filename='MedLedger-full-'+new Date().toISOString().replace(/[:.]/g,'-')+'-'+crypto.randomBytes(4).toString('hex')+'.sqlite',local=path.join(folder,filename);
  try{
   await backup(this.db,local);
   const check=new (require('node:sqlite').DatabaseSync)(local,{readOnly:true});
   try{if(check.prepare('PRAGMA quick_check').get().quick_check!=='ok')throw Error('SQLite backup validation failed.');}finally{check.close();}
   const destination=this.remote.replace(/\/$/,'')+'/'+filename;
   await this.execute(this.binary,['copyto','--config',this.config,'--immutable','--retries','3',local,destination],{timeout:30*60*1000,maxBuffer:128*1024});
   return filename;
  }finally{fs.rmSync(folder,{recursive:true,force:true});}
 }
 async close(){clearInterval(this.timer);clearTimeout(this.initial);if(this.task)await this.task;}
}
module.exports={DriveBackup};
