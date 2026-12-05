const $=id=>document.getElementById(id);
async function run(command){
  const path='/data/adb/modules/rootguard_pro/bin/rootguardd';
  if(typeof ksu!=='undefined'&&typeof ksu.exec==='function'){
    return new Promise((resolve,reject)=>{
      const cb='__rgcb_'+Date.now();
      window[cb]=(errno,stdout,stderr)=>{delete window[cb];if(errno)reject(new Error(stderr||'CLI failed'));else{try{resolve(JSON.parse(stdout))}catch(e){reject(e)}}};
      try{const r=ksu.exec(path+' --cli '+command,'',cb);if(typeof r==='string'){delete window[cb];resolve(JSON.parse(r));}}catch(e){delete window[cb];reject(e)}
    });
  }
  throw new Error('目前預覽版只提供 Root 管理器內建 WebUI CLI；外部瀏覽器 HTTP API 尚未啟用。');
}
async function refresh(){try{$('error').textContent='';$('status').textContent=JSON.stringify(await run('status'),null,2)}catch(e){$('error').textContent=String(e)}}
async function scan(){try{$('error').textContent='';$('result').textContent=JSON.stringify(await run('scan'),null,2)}catch(e){$('error').textContent=String(e)}}
$('refresh').addEventListener('click',refresh);$('scan').addEventListener('click',scan);refresh();
