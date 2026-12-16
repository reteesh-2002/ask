import fs from 'node:fs';
import assert from 'node:assert/strict';
const rows=fs.readFileSync(new URL('control.jsonl',import.meta.url),'utf8').trim().split('\n').map(JSON.parse);
const percentile=(xs,p)=>xs.toSorted((a,b)=>a-b)[Math.ceil(xs.length*p)-1];
const mean=xs=>xs.reduce((a,b)=>a+b,0)/xs.length;
const groups=['qwen3:1.7b','granite3.1-moe:1b'].map(name=>rows.filter(r=>r.model===name).sort((a,b)=>a.id-b.id));
for(const group of groups){
 assert.equal(group.length,100);
 group.forEach((r,i)=>assert.equal(r.id,i+1));
 const warm=group.filter(r=>!r.cold&&!r.error),cold=group.filter(r=>r.cold);
 const stat=(field,p=.5,data=warm)=>Math.round(percentile(data.map(r=>r[field]),p));
 const count=field=>group.filter(r=>r[field]).length;
 console.log(group[0].model,{exact:count('exact'),semantic:count('semantic'),cutoff:count('cutoff'),failed:count('error'),warmMs:stat('ms'),p95:stat('ms',.95),firstMs:stat('firstMs'),coldMs:stat('ms',.5,cold),decodeTps:Math.round(percentile(warm.map(r=>1000*r.tokens/r.decodeMs),.5)),meanCpu:mean(warm.map(r=>r.cpuPct)).toFixed(1),peakMiB:stat('peakMiB',1,group),peakC:stat('peakC',1,group),swapKiB:group.reduce((s,r)=>s+r.swapDeltaKiB,0),starts:cold.map(r=>r.startC)});
}
const delta=groups[0].map((r,i)=>Number(!!r.exact)-Number(!!groups[1][i].exact));
const margin=1.96*Math.sqrt(mean(delta.map(v=>(v-mean(delta))**2))/99);
console.log('Paired exact difference in points, approximate 95% interval', [mean(delta),mean(delta)-margin,mean(delta)+margin].map(v=>(100*v).toFixed(1)));
