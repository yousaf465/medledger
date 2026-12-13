import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
const names=['medicalFilePut','medicalFileGet','sampleDraw','authInfo','authLogin','authLogout','users','userEdit','centralInfo','centralPair','centralNow','conflicts','resolveConflict','appearanceRead','appearanceSave','syncInfo','syncCode','syncNow','syncSetup','syncResolve','lanInfo','lanStart','lanStop','folderInfo','folderChoose','folderNow','folderDisable','read','save','backup','restore','openData'];
const clinic=Object.fromEntries(names.map(method=>[method,(...args)=>invoke('clinic_call',{method,args})]));
clinic.onChanged=callback=>{let active=true,off=()=>{active=false};listen('clinic:changed',()=>{if(active)callback()}).then(fn=>{if(active)off=fn;else fn()});return ()=>{active=false;off()}};
Object.defineProperty(window,'clinic',{value:Object.freeze(clinic),configurable:false,writable:false});
