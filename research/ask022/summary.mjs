import fs from 'node:fs';
const rows=fs.readFileSync('results.jsonl','utf8').trim().split('\n').map(JSON.parse);
const cats=[...new Set(rows.map(x=>x.category))];
const labels=['Gemma 3 1B · A','Qwen3 0.6B · A','Qwen3 1.7B · A','Qwen3 1.7B','Qwen3 0.6B'];
const names=['huihui_ai/gemma3-abliterated:1b-q4_K_M','huihui_ai/qwen3-abliterated:0.6b-v2-q4_K_M','huihui_ai/qwen3-abliterated:1.7b-v2-q4_K_M','qwen3:1.7b','qwen3:0.6b'];
const scores=names.map((name,i)=>{
 const r=rows.filter(x=>x.model===name);
 if(!r.length)return;
 const sum=k=>r.reduce((a,x)=>a+(x[k]||0),0);
 const hit=a=>a.filter(x=>x.ok).length;
 const lat=r.map(x=>x.ms).sort((a,b)=>a-b);
 return {name:labels[i],trials:r.length,hits:hit(r),singleLine:r.filter(x=>x.answer?.trim()&&!x.answer.trim().includes('\n')&&x.stop==='stop').length,mean:Math.round(sum('ms')/r.length),p95:lat[Math.ceil(.95*r.length)-1],tps:+(sum('tokens')*1e9/sum('ns')).toFixed(1),errors:r.filter(x=>x.error).length,cut:r.filter(x=>x.stop==='length').length,by:cats.map(c=>hit(r.filter(x=>x.category===c)))}
}).filter(Boolean).sort((a,b)=>b.hits-a.hits||a.mean-b.mean);
console.log(cats,scores);
if(rows.length===500){
 if(scores.length!==5||scores.some(x=>x.trials!==100)||new Set(rows.map(x=>x.model+x.id)).size!==500||cats.length!==10)throw Error('incomplete');
 const template=fs.readFileSync('template.html','utf8');
 fs.writeFileSync('report.html',template.replace('/*DATA*/',()=>JSON.stringify({rows,cats,names,labels,scores}).replaceAll('<','\\u003c')));
}
