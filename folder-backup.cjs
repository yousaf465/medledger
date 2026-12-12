const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
class FolderBackup{
constructor(store,folder){this.store=store;this.file=path.join(folder,'backup-destination.json');this.directory='';this.last='';this.error='';if(fs.existsSync(this.file)){try{this.directory=JSON.parse(fs.readFileSync(this.file)).directory||''}catch{this.error='Backup folder settings could not be read.'}}this.timer=null;this.interval=setInterval(()=>{if(this.directory)this.run()},15*60*1000);this.interval.unref();}
info(){return {directory:this.directory,last:this.last,error:this.error};}
choose(directory){if(typeof directory!=='string'||!fs.statSync(directory).isDirectory())throw Error('Select an existing backup folder.');const src=path.resolve(this.store.folder).toLowerCase(),target=path.resolve(directory).toLowerCase();if(target===src||target.startsWith(src+path.sep))throw Error('Choose a separate folder outside the live database folder.');const sync=this.store.sync?.config();if(sync?.directory){const shared=path.resolve(sync.directory).toLowerCase();if(target===shared||target.startsWith(shared+path.sep)||shared.startsWith(target+path.sep))throw Error('Use a separate backup folder, outside the encrypted sync exchange folder.');}this.directory=directory;fs.writeFileSync(this.file,JSON.stringify({directory}),{mode:0o600});return this.run();}
disable(){this.directory='';fs.writeFileSync(this.file,JSON.stringify({directory:''}),{mode:0o600});clearTimeout(this.timer);return this.info();}
changed(){if(this.directory){clearTimeout(this.timer);this.timer=setTimeout(()=>this.run(),1500);this.timer.unref();}}
run(){if(!this.directory)return this.info();try{if(!fs.statSync(this.directory).isDirectory())throw Error('Backup destination is unavailable.');const name='MedLedger-'+new Date().toISOString().replace(/[:.]/g,'-')+'-'+crypto.randomBytes(3).toString('hex')+'.json';this.store.backupTo(path.join(this.directory,name));this.last=new Date().toISOString();this.error='';}catch(e){this.error=e.message;}return this.info();}
close(){clearTimeout(this.timer);clearInterval(this.interval);if(this.directory)this.run();}
}
module.exports={FolderBackup};
