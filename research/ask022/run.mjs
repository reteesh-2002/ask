import fs from 'node:fs';
const api=async(path,body)=>{let r=await fetch('http://127.0.0.1:11434/api/'+path,body?{method:'POST',signal:AbortSignal.timeout(30000),body:JSON.stringify(body)}:{});let v=await r.json();if(!r.ok||v.error)throw Error(v.error);return v};
const suite=[];let category;
for(const line of fs.readFileSync('questions.txt','utf8').trim().split('\n')){
 if(!line.includes('|')){category=line;continue}
 let [q,key]=line.split('|');suite.push({category,q,key})
}
const models=(await api('tags')).models;
if(models.length!==5||suite.length!==100||new Set(suite.map(x=>x.q)).size!==100)throw Error('inventory');
const system='Reply with the exact answer only, no explanation. For Linux files and Git give one command. Use digits for numbers.';
const options={temperature:0,num_thread:2,num_ctx:2048,num_predict:32,seed:123};
const fd=fs.openSync('results.jsonl','wx');
for(const {name:model,digest} of models){
 console.log(model);
 let hits=0;
 try{for(const [i,item] of suite.entries()){
 const t=performance.now();let result={};
 try{
 let v=await api('chat',{model,stream:false,think:false,keep_alive:'30s',options,messages:[{role:'system',content:system},{role:'user',content:item.category+': '+item.q}]});
 const answer=v.message.content;
 const normalized=answer.trim().replace(/^([`"' ])([\s\S]*)\1$/,'$2').trim();
 const ok=item.key.split(';').includes(normalized);
 if(ok)hits++;
 result={answer,ok,tokens:v.eval_count,ns:v.eval_duration,stop:v.done_reason};
 }catch(e){result={ok:false,error:String(e)}}
 fs.writeSync(fd,JSON.stringify({model,digest,id:i+1,...item,...result,ms:Math.round(performance.now()-t)})+'\n');
 if((i+1)%25===0)console.log(i+1,hits)
 }}finally{await api('chat',{model,messages:[],stream:false,keep_alive:0})}
}
fs.closeSync(fd);
