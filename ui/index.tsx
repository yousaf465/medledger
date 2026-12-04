import React from 'react';
import {createRoot} from 'react-dom/client';
import App from './AccountGate';
import {applyAppearance} from './Appearance';
async function start(){try{applyAppearance(await (window as any).clinic.appearanceRead())}catch{applyAppearance({})}createRoot(document.getElementById('root')!).render(<App/>);}
start();
