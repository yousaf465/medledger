const esbuild=require('esbuild');const fs=require('node:fs');
fs.mkdirSync('dist',{recursive:true});
esbuild.buildSync({entryPoints:['ui/index.tsx'],bundle:true,minify:true,jsx:'automatic',alias:{'node:crypto':require('node:path').resolve('ui/browser-crypto.cjs')},outfile:'dist/app.js',define:{'process.env.NODE_ENV':'"production"'},legalComments:'linked'});
if(process.env.MEDLEDGER_TAURI==='1')esbuild.buildSync({entryPoints:['desktop/bridge.js'],bundle:true,format:'iife',outfile:'dist/bridge.js'});
fs.writeFileSync('dist/index.html',`<!DOCTYPE html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src ${process.env.MEDLEDGER_TAURI==='1'?'ipc: http://ipc.localhost':'\'none\''}; font-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'"><title>MedLedger Local</title><link rel="stylesheet" href="app.css"></head><body><div id="root"></div>${process.env.MEDLEDGER_TAURI==='1'?'<script src="bridge.js"></script>':''}<script src="app.js"></script></body></html>`);

esbuild.buildSync({entryPoints:['lan.cjs'],bundle:true,platform:'node',format:'cjs',outfile:'lan-bundle.cjs',legalComments:'linked'});
