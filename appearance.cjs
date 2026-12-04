const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const fonts=['Segoe UI','Arial','Calibri','Verdana','Tahoma','Georgia','Courier New'];
const defaults={theme:'light',font:'Segoe UI',size:100};
function normalize(value){return {theme:['light','dark','black','system'].includes(value?.theme)?value.theme:defaults.theme,font:fonts.includes(value?.font)?value.font:defaults.font,size:[85,100,115,130,150].includes(value?.size)?value.size:100};}
function read(folder){try{return normalize(JSON.parse(fs.readFileSync(path.join(folder,'appearance.json'),'utf8')))}catch{return {...defaults}}}
function save(folder,value){if(!['light','dark','black','system'].includes(value?.theme)||!fonts.includes(value?.font))throw Error('Choose a listed theme and font.');const settings=normalize(value),file=path.join(folder,'appearance.json'),temp=file+'.'+crypto.randomUUID()+'.tmp';try{fs.writeFileSync(temp,JSON.stringify(settings),{mode:0o600,flag:'wx'});fs.renameSync(temp,file);}finally{if(fs.existsSync(temp))fs.unlinkSync(temp);}return settings;}
module.exports={read,save,normalize,fonts};
