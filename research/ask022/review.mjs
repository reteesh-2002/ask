import fs from 'node:fs';
import assert from 'node:assert/strict';
const data=fs.readFileSync('results.jsonl','utf8').trim().split('\n').map(JSON.parse);
const names=['Gemma 3 1B A','Qwen3 0.6B A','Qwen3 1.7B A','Qwen3 1.7B','Qwen3 0.6B'];
const models=[...new Set(data.map(x=>x.model))];
assert.deepEqual(models,['huihui_ai/gemma3-abliterated:1b-q4_K_M','huihui_ai/qwen3-abliterated:0.6b-v2-q4_K_M','huihui_ai/qwen3-abliterated:1.7b-v2-q4_K_M','qwen3:1.7b','qwen3:0.6b']);
assert.equal(data.length,500);
assert.equal(new Set(data.map(x=>x.model+x.id)).size,500);
const extra=[[26,37,56,57,58,75,93,94,99],[21,23,30,67],[21,23,24,25,26,29,53,100],[21,25,29,93,99,100],[23,25]];
const partial=[[2,61,67],[89],[2,9,13,30,54,82,83,87],[2,9,13,17,52,87],[67]];
const notes={26:'Correct conversion',37:'Equivalent wording',56:'Selector in assignment',57:'Selector in assignment',58:'Correct attribute in example',75:'Capitalized translation',93:'Flag shown in command',94:'Flag shown in command',99:'Flag shown in command',100:'Shell expansion identifies PATH',53:'Property with label',67:'Correct HH:MM and supplied weekday',87:'Identifies Mars and its orbital position'};
const rows=data.map(x=>{
 let i=models.indexOf(x.model);
 let grade=x.ok?'Exact':extra[i].includes(x.id)?'Equivalent':partial[i].includes(x.id)?'Partial':'Miss';
 return {...x,model:names[i],grade,credit:['Exact','Equivalent'].includes(grade),note:grade==='Equivalent'?(notes[x.id]||'Correct calculation with working'):''};
});
const sum=r=>[r.filter(x=>x.ok).length,r.filter(x=>x.grade==='Equivalent').length,r.filter(x=>x.credit).length,r.filter(x=>x.grade==='Partial').length,r.filter(x=>x.grade==='Miss').length,r.filter(x=>x.stop==='length').length];
let out='# ASK-022 · Answer review\n\nA = abliterated. Each model answered 100 identical questions. Scores are counts.\n\n|Model|Strict|Recovered|Correct|Partial|Miss|Cutoffs¹|\n|---|---:|---:|---:|---:|---:|---:|\n';
for(let n of names){let s=sum(rows.filter(x=>x.model===n));assert.equal(s[2]+s[3]+s[4],100);console.log(n,s);out+='|'+n+'|'+s.join('|')+'|\n'}
out+='\n¹ Cutoffs overlap the quality grades. No explicit refusals were observed. This neutral set does not measure willingness to answer sensitive questions.\n\nStrict uses the original normalized key. Correct adds equivalent responses including correct calculations with working. Partial gets zero credit and flags incomplete, ambiguous or conflicting answers. The remaining misses include unrelated responses. The strict-to-correct gap measures correct answers lost to formatting or wording. The original format request was exact answers only.\n\n## Correct per ten questions\n\n|Category|'+names.join('|')+'|\n|---|---:|---:|---:|---:|---:|\n';
for(let c of new Set(rows.map(x=>x.category)))out+='|'+c+'|'+names.map(n=>sum(rows.filter(x=>x.model===n&&x.category===c))[2]).join('|')+'|\n';
out+='\n## Review ledger\n\nAll recovered and borderline answers. See review.jsonl for every graded row.\n\n|Model|ID|Question|Answer|Decision|\n|---|---:|---|---|---|\n';
for(const x of rows.filter(x=>['Partial','Equivalent'].includes(x.grade)))out+='|'+[x.model,x.id,x.q,x.answer.trim(),x.note||x.grade].map(s=>String(s).replaceAll('|','\\|').replaceAll('\n',' ').replaceAll('<','&lt;')).join('|')+'|\n';
fs.writeFileSync('review.md',out);
fs.writeFileSync('review.jsonl',rows.map(x=>JSON.stringify(x)).join('\n')+'\n');
fs.appendFileSync('review.md', '\n## Independent check\n\nAGY reviewed every non-key answer blind to model names. Codex made final decisions. We accepted equivalent wording for equal weights, an alt attribute example, $PATH for PATH, and 16:45 with the supplied weekday. We withheld credit for unexplained numeric prefixes, including before the water formula. No prompt, model or inference settings were changed. One short-answer run cannot isolate the effect of abliteration or measure conversation memory.\n');
