import { mockIPC, mockWindows } from '@tauri-apps/api/mocks'
import '../src/theme.css'
import '../src/style.css'
import '../src/shell.css'
import '../src/redesign.css'
import '../src/welcome.css'
import '../src/mods.css'
import definitions from './definitions.json'
import profile from './profile.json'
mockWindows('main')
mockIPC((cmd) => {
 if (cmd === 'plugin:event|listen') return 1
 if(cmd === 'benchmark_history')return {active:false,cacheReady:false,virageInstalled:false,downloading:false,virageVersion:null,runs:[]}
 return null
})
const { state } = await import('../src/state')
const { setLanguage } = await import('../src/i18n')
await setLanguage('es', 'es')
const launch = {autoMinimize:false,autoRuntimes:false,gameLanguage:'es-MX',disableNativeMods:true,gpuCrashDiagnostics:false,mfgUnlocker:'',...profile.launch}
const paths = {gameDir:'C:\\Juego (demostración)',larpExe:'C:\\VODKA\\vodka.exe',dataDir:'C:\\VODKA\\data',cacheDir:'C:\\VODKA\\cache',bindings:'',shaderReplace:'',modsDir:''}
const config:any = {launch,paths,activeProfile:'Sin FG · demostración',profiles:{},language:'es',theme:{preset:'ember',colors:{}},rememberWindowState:true,rainFixDefaultV090:true}
state.config=config
const {bindingDefaults,defaultKeys}=await import('../src/pages/settings/bindings');state.bindingsState={...bindingDefaults,enabled:true,keys:defaultKeys};state.bindingsSource='default' as any
state.boot={config,firstRun:false,appVersion:'0.9',systemLanguage:'es',defaultLaunch:launch,definitions,singleKeyActions:[],configPath:'Demostración',notice:null,startupStatus:null,platform:{updateMode:'manual',archive:'vodka-win64.zip',profile:true,agility:true,shortcut:true,requiredChecks:['cpu','gamefiles','shaders'],actions:['play','shaders','profile','benchmark'],runtimeDir:'C:\\VODKA',core:paths.larpExe,shaderDir:null,dataDir:paths.dataDir,cacheDir:paths.cacheDir,logs:'C:\\VODKA\\logs',runnerChoices:[],defaultPins:{},pickers:[['gameDir','directory']],prefixes:null,importPath:null,keyHints:[],messages:[]}} as any
state.values={...profile.settings}; state.definitions=new Map(definitions.map(d=>[d.key,d])); state.settingsLoaded=true
state.hardware={arch:'ampere',gpu:'NVIDIA RTX 3050 Laptop · demostración',vendorId:0x10de,vramBytes:4*2**30,logicalCores:12,os:'Windows · demostración',displayWidth:1920,displayHeight:1080}
state.hardwarePending=false;state.ready=true;state.runtimesChecked=true;state.saveSources=[]
state.mods={folders:[],mods:[],noMods:true,warnings:[],vise:null}
state.saveOverview={dataDir:paths.dataDir,current:{dataDir:paths.dataDir,path:paths.dataDir,slots:0,newest:null,label:null},backups:[]}
for(const k of ['gameDir','larpExe','dataDir','cacheDir'])state.pathStates[k as keyof typeof paths]={state:'ok',detail:'Demostración'}
const {applyThemeToDocument}=await import('../src/palette');applyThemeToDocument(config.theme)
const shell=await import('../src/shell')
const {showLowSpecsWelcome}=await import('../src/welcome')
const style=document.createElement('style');style.textContent='.capture-label{position:fixed;bottom:4px;right:12px;z-index:99999;font:600 11px system-ui;color:#fff;background:#27231f;padding:5px 9px;border-radius:4px;pointer-events:none}';document.head.append(style)
const badge=document.createElement('div');badge.className='capture-label';badge.textContent='DEMOSTRACIÓN · Datos ficticios · Sin juego ni mediciones';document.body.append(badge)
const {appendLogs}=await import('../src/pages/logs')
appendLogs([{source:'launcher',text:'Vista de demostración. No se ha iniciado el juego.'}], '12:00')
;(window as any).captureView=async(id:string)=>{
 document.querySelectorAll('dialog').forEach(d=>d.remove())
 state.firstRunPending=id==='primer-inicio';state.ready=!state.firstRunPending
 state.tab='Settings';state.subTab='';state.settingsTab='graphics'
 const map:Record<string,string>={graficos:'graphics',pantalla:'display',controles:'controls',juego:'game',lanzador:'launcher',avanzado:'advanced',experimental:'experimental',teclas:'keybinds',version:'version'}
 if(map[id])state.settingsTab=map[id] as any
 else if(id==='inicio'||id==='bienvenida'||id==='primer-inicio')state.tab='Play'
 else if(id==='benchmark')state.tab='Benchmark'
 else if(id==='partidas')state.tab='Saves'
 else if(id==='mods')state.tab='Mods'
 else if(id==='sistema') {state.tab='System';state.subTab='Health'}
 else if(id==='registros')state.tab='Logs'
 shell.mountShell();shell.renderPane()
 if(id==='bienvenida')showLowSpecsWelcome()
 await document.fonts.ready
}
await (window as any).captureView('graficos')
;(window as any).captureReady=true
