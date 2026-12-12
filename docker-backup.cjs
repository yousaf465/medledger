// Run inside the existing Docker container; return one JSON snapshot on stdout.
const password=process.env.MEDLEDGER_PASSWORD,username=process.env.MEDLEDGER_USERNAME||'admin';
if(!password)throw Error('Server administrator password is not configured.');
(async()=>{
 const base='http://127.0.0.1:'+String(process.env.PORT||8080),headers={Origin:base,'X-MedLedger-Web':'1','Content-Type':'application/json'};
 const login=await fetch(base+'/api/login',{method:'POST',headers,body:JSON.stringify({username,password})});
 if(!login.ok)throw Error('Backup authentication failed ('+login.status+').');
 const cookie=login.headers.get('set-cookie')?.split(';')[0];if(!cookie)throw Error('Missing backup session.');
 const response=await fetch(base+'/api/backup',{headers:{Cookie:cookie}});if(!response.ok)throw Error('Backup export failed ('+response.status+').');
 const json=await response.text();const backup=JSON.parse(json);
 if(backup.format!=='MedLedger Local'||backup.version!==1||!backup.state)throw Error('Invalid server backup.');
 process.stdout.write(json+'\n');
})().catch(e=>{console.error(e.message);process.exitCode=1});
