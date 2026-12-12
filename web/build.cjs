const fs=require('node:fs'),path=require('node:path'),esbuild=require('esbuild');
const root=path.join(__dirname,'..');process.chdir(root);fs.mkdirSync('web-dist',{recursive:true});
esbuild.buildSync({entryPoints:['ui/index.tsx'],bundle:true,minify:true,jsx:'automatic',alias:{'node:crypto':require('node:path').resolve('ui/browser-crypto.cjs')},outfile:'web-dist/app.js',define:{'process.env.NODE_ENV':'"production"'},legalComments:'linked'});
for(const name of ['bridge.js','login.html','login.js','login.css'])fs.copyFileSync(path.join('web',name),path.join('web-dist',name));
fs.writeFileSync('web-dist/index.html','<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>MedLedger Web</title><link rel="stylesheet" href="/app.css"></head><body><div id="root"></div><script src="/bridge.js"></script><script src="/app.js"></script></body></html>');
