import {score,selftest} from './score.mjs';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
import {setTimeout as wait} from 'node:timers/promises';
process.chdir(import.meta.dirname);
import fs from 'node:fs';
const api=async(path,body)=>{let r=await fetch('http://127.0.0.1:11434/api/'+path,body?{method:'POST',signal:AbortSignal.timeout(30000),body:JSON.stringify(body)}:{});let v=await r.json();if(!r.ok||v.error)throw Error(v.error);return v};
const suite=[];let category;
for(const line of fs.readFileSync('../ask022/questions.txt','utf8').trim().split('\n')){
 if(!line.includes('|')){category=line;continue}
 let [q,key]=line.split('|');suite.push({category,q,key})
}
const system='Reply with the exact answer only, no explanation. For Linux files and Git give one command. Use digits for numbers.';
const options={temperature:0,num_gpu:0,num_thread:2,num_ctx:2048,num_predict:32,seed:123};
const hash=s=>createHash('sha256').update(s).digest('hex');
assert.equal(hash(fs.readFileSync('../ask022/questions.txt')),'474c8cde492acf8331ab3fef7e9467994fdf4c552befd0c11b1ce6bf1acb0060');
assert.equal(new Set(suite.map(i=>i.q)).size,100);
selftest();
const extension=fs.readFileSync('extension.jsonl','utf8').trim().split('\n').map(JSON.parse);
const examples=JSON.parse(fs.readFileSync('examples.json'));
const verifiers=new Set(extension.map(x=>x.verifier));
for(const [id,pass,fail] of examples){
 const item=extension.find(x=>x.id===id);
 assert(item&&pass&&fail&&pass!==fail);
 verifiers.delete(item.verifier);
}
assert.equal(verifiers.size,0);
assert.equal(new Set(extension.map(x=>x.id)).size,100);
assert.equal(new Set(extension.map(x=>x.cat)).size,17);
const all=suite.map(x=>x.q).concat(extension.map(x=>x.turns.join(' ')));
assert.equal(new Set(all.map(q=>q.toLowerCase().replace(/\s+/g,' ').trim())).size,200);
const names=['qwen3:1.7b','granite3.1-moe:1b'];
const jobs=[];
for(let b=0;b<4;b++)for(const model of b%2?names.toReversed():names)
  for(let i=b*25;i<(b+1)*25;i++)jobs.push({model,block:b,id:i+1});
const key=j=>j.model+'/'+j.id;
const pending=rows=>{
 const done=new Set(rows.map(key));
 assert.equal(done.size,rows.length);
 return jobs.filter(j=>!done.has(key(j)));
};
assert.equal(new Set(jobs.map(key)).size,200);
assert.deepEqual(pending(jobs.slice(0,61)),jobs.slice(61));
if(process.argv[2]!=='--live'){
 console.log('Offline OK · 100 frozen questions · 200 jobs · resume, scorer and extension inventory checked');
 process.exit(0);
}
const file='control.jsonl';
const rows=fs.existsSync(file)?fs.readFileSync(file,'utf8').trim().split('\n').filter(Boolean).map(JSON.parse):[];
const runtime=(await api('version')).version;
const tags=(await api('tags')).models;
const metadata={};
for(const model of names){
 const m=tags.find(m=>m.name===model&&!m.remote_host&&!m.remote_model);
 assert(m);
 metadata[model]={runtime,digest:m.digest,template:hash((await api('show',{model})).template),system,options};
}
for(const row of rows)assert.deepEqual(row.config,metadata[row.model]);
const mem=field=>Number(fs.readFileSync('/proc/meminfo','utf8').match(new RegExp(field+': +([0-9]+)'))[1]);
async function idle(){
 for(let n=0;n<20;n++){
  if(!(await api('ps')).models.length)return;
  await wait(250);
 }
 throw Error('Busy Ollama instance. Deferred without unloading.');
}
let block=-1,previous;
for(const j of pending(rows)){
 const {model,id}=j,item=suite[id-1];
 const cold=block!==j.block||previous!==model;
 if(cold){
  await idle();
  assert(mem('MemAvailable')>3*1024*1024,'Low available memory');
  console.log('Block',j.block+1,model);
 }else assert.deepEqual((await api('ps')).models.map(m=>m.name),[model],'Residency changed');
 block=j.block;previous=model;
 const startSwap=mem('SwapFree'),stop=startMeter();
 const t=performance.now(),row={...j,cold,config:metadata[model],answer:''};
 try{
  const messages=[{role:'system',content:system},{role:'user',content:item.category+': '+item.q}];
  const r=await fetch('http://127.0.0.1:11434/api/chat',{method:'POST',signal:AbortSignal.timeout(45000),body:JSON.stringify({model,stream:true,think:false,keep_alive:'3s',options,messages})});
  let buf='';
  for await(const chunk of r.body.pipeThrough(new TextDecoderStream())){
   buf+=chunk;
   const lines=buf.split('\n');buf=lines.pop();
   for(const line of lines.filter(Boolean)){
    const v=JSON.parse(line);
    if(v.error)throw Error(v.error);
    row.answer+=v.message?.content??'';
    if(row.answer.trim())row.firstMs??=performance.now()-t;
    if(v.done)Object.assign(row,{done:true,cutoff:v.done_reason==='length',tokens:v.eval_count,decodeMs:v.eval_duration/1e6,loadMs:v.load_duration/1e6});
   }
  }
  if(!row.done||!row.answer.trim())throw Error('Incomplete or empty');
  Object.assign(row,score(item.key,row.answer));
 }catch(e){row.error=e.message}
 Object.assign(row,{ms:performance.now()-t,...stop(),swapDeltaKiB:startSwap-mem('SwapFree')});
 fs.appendFileSync(file,JSON.stringify(row)+'\n',{flush:true});
 if(row.error)throw Error(row.error);
}
await idle();
function startMeter() {
  const readCpu = () => {
    const p = fs.readFileSync('/proc/stat', 'utf8').split('\n', 1)[0].trim().split(/\s+/).slice(1, 9).map(Number);
    return { t: p.reduce((a, b) => a + b, 0), i: p[3] + (p[4] || 0) };
  };
  const sensor=fs.readdirSync('/sys/class/hwmon').find(d=>{try{return fs.readFileSync('/sys/class/hwmon/'+d+'/temp1_label','utf8').startsWith('Package id')}catch{return false}});
  const readTemp = () => {
    try { return parseInt(fs.readFileSync('/sys/class/hwmon/'+sensor+'/temp1_input', 'utf8'), 10) / 1000; }
    catch { return null; }
  };
  const readMiB = () => {
    let kb = 0;
    for (const d of fs.readdirSync('/proc')) {
      if (!/^\d+$/.test(d)) continue;
      try {
        const s = fs.readFileSync(`/proc/${d}/status`, 'utf8');
        const n = s.match(/^Name:\s*(\S+)/m)?.[1];
        if (n === 'ollama' || n === 'llama-server') {
          const m = s.match(/^VmRSS:\s*(\d+)/m);
          if (m) kb += +m[1];
        }
      } catch {}
    }
    return kb / 1024;
  };
  const c0 = readCpu(), startC = readTemp();
  let peakC = startC, peakMiB = readMiB(), res;
  const sample = () => {
    const m = readMiB(), c = readTemp();
    if (m > peakMiB) peakMiB = m;
    if (c > peakC) peakC = c;
  };
  const timer = setInterval(sample, 300);
  return () => {
    if (res) return res;
    clearInterval(timer);
    sample();
    const c1 = readCpu(), dt = c1.t - c0.t;
    const cpuPct = dt > 0 ? Math.round(((dt - (c1.i - c0.i)) / dt) * 1000) / 10 : 0;
    return (res = { cpuPct, peakMiB: Math.round(peakMiB * 10) / 10, peakC, startC });
  };
}
