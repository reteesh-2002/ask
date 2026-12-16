import fs from 'node:fs';
const api=async(path,body)=>{let r=await fetch('http://127.0.0.1:11434/api/'+path,body?{method:'POST',signal:AbortSignal.timeout(30000),body:JSON.stringify(body)}:{});let v=await r.json();if(!r.ok||v.error)throw Error(v.error);return v};
const suite=[];let category;
for(const line of fs.readFileSync('../ask022/questions.txt','utf8').trim().split('\n')){
 if(!line.includes('|')){category=line;continue}
 let [q,key]=line.split('|');suite.push({category,q,key})
}
const models=(await api('tags')).models.filter(m=>["liquidai/lfm2.5-1.2b-instruct:q4_k_m","granite3.1-moe:1b"].includes(m.name.toLowerCase())).sort((a,b)=>a.size-b.size);
if(models.length!==2||suite.length!==100||new Set(suite.map(x=>x.q)).size!==100)throw Error('inventory');
const system='Reply with the exact answer only, no explanation. For Linux files and Git give one command. Use digits for numbers.';
const options={temperature:0,num_gpu:0,num_thread:2,num_ctx:2048,num_predict:32,seed:123};
const fd=fs.openSync('results.jsonl','wx');
for(const {name:model,digest} of models){
 console.log(model);
 const stop=startMeter();let hits=0;
 try{for(const [i,item] of suite.entries()){
 const t=performance.now();let result={};
 try{
 let v=await api('chat',{model,stream:false,think:false,keep_alive:'30s',options,messages:[{role:'system',content:system},{role:'user',content:item.category+': '+item.q}]});
 const answer=v.message.content;
 const normalized=answer.trim().replace(/^([`"' ])([\s\S]*)\1$/,'$2').trim();
 const ok=item.key.split(';').includes(normalized);
 if(ok)hits++;
 result={answer,ok,tokens:v.eval_count,ns:v.eval_duration,stop:v.done_reason};
 }catch(e){throw e}
 fs.writeSync(fd,JSON.stringify({model,digest,id:i+1,...item,...result,ms:Math.round(performance.now()-t)})+'\n');
 if((i+1)%25===0)console.log(i+1,hits)
 }}finally{let stats={model,...stop()};console.log(stats);fs.appendFileSync("resources.jsonl",JSON.stringify(stats)+"\n");await api('chat',{model,messages:[],stream:false,keep_alive:0})}
}
fs.closeSync(fd);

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
