'use strict';

const $ = id => document.getElementById(id);
const paths = {
  search:'M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0M16 16l6 6',
  go:'M4 12h16M13 5l7 7-7 7',
  back:'M15 4l-8 8 8 8', forward:'M9 4l8 8-8 8',
  home:'M3 10l9-8 9 8v9q0 2-2 2h-4v-7H9v7H5q-2 0-2-2Z',
  reload:'M20 6v5h-5M20 11a8 8 0 1 0-2 7',
  agent:'M5 6h14a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3M12 6V2M8 11v4m8-4v4',
  menu:'M3 5h18M3 12h18M3 19h12',
  close:'M6 6l12 12M6 18 18 6',
  eye:'M2 12Q12-4 22 12 12 28 2 12M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0',
  eyeOff:'M2 12Q4 8 7 7M10 5Q17 4 22 12l-3 4m-3 2Q9 22 2 12M3 3l18 18',
  moon:'M20 15a9 9 0 0 1-11-12 9.5 9.5 0 1 0 11 12Z',
  sun:'M17 12a5 5 0 1 1-10 0 5 5 0 0 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1',
  star:'M12 2l3.2 6.4 7 1-5 5 .9 7-6.1-3.3-6.1 3.3.9-7-5-5 7-1Z',
  mark:'M5 21V5q0-2 2-2h10q2 0 2 2v16l-7-4ZM9 10h6m-3-3v6',
  history:'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 7v5l4 2',
  download:'M12 3v12M6 9l6 6 6-6M3 16v3q0 2 2 2h14q2 0 2-2v-3',
  private:'M3 20V11a9 9 0 0 1 18 0v9q0 3-3 0l-2-2-3 3q-1 1-2 0l-3-3-2 2q-3 3-3 0M9 10v3m6-3v3',
  share:'M8 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0M21 5a3 3 0 1 1-6 0 3 3 0 0 1 6 0M21 19a3 3 0 1 1-6 0 3 3 0 0 1 6 0M8 11l7-5m-7 7 7 5',
  monitor:'M4 3h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V5q0-2 2-2M12 17v4M8 21h8',
  phone:'M7 2h10q2 0 2 2v16q0 2-2 2H7q-2 0-2-2V4q0-2 2-2M11 18h2',
  toolbox:'M4 7h16q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V9q0-2 2-2M8 7V5q0-2 2-2h4q2 0 2 2v2',
  settings:'M6 3h12l5 9-5 9H6l-5-9ZM16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0',
  find:'M12 21H6q-2 0-2-2V5q0-2 2-2h8l5 5v2M13 3v5h5M19 15a4 4 0 1 1-8 0 4 4 0 0 1 8 0M18 18l4 4',
  copy:'M10 7h9q2 0 2 2v11q0 2-2 2h-9q-2 0-2-2V9q0-2 2-2M4 17q-1 0-1-2V4q0-2 2-2h9',
  read:'M12 6Q8 3 2 4v15q6-1 10 2 4-3 10-2V4q-6-1-10 2v15',
  full:'M3 9V3h6m6 0h6v6M3 15v6h6m6 0h6v-6',
  keyboard:'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2M6 9h.3m3.7 0h.3m3.7 0h.3m3.7 0h.3M7 12h.3m4.7 0h.3m4.7 0h.3M9 15h6',
  plus:'M4 12h16M12 4v16',
  logout:'M10 3H5q-2 0-2 2v14q0 2 2 2h5M9 12h13m-5-5 5 5-5 5',
  note:'M6 3h8l6 6v10q0 2-2 2H6q-2 0-2-2V5q0-2 2-2M14 3v6h6M8 13h8m-8 4h6',
  sleep:'M9 3a9 9 0 1 0 12 12M13 3h8l-8 8h8',
  top:'M5 4h14M12 8v13M6 14l6-6 6 6',
  fix:'M3 7h18M3 17h18M8 4v6m8 4v6',
  check:'M4 12l5 5 11-11',
  trash:'M3 6h18M6 6l1 15h10l1-15M9 6V3h6v3m-5 4v7m4-7v7'
};

function el(tag, text, cls) {
  const node=document.createElement(tag);
  if(text!=null) node.textContent=text;
  if(cls) node.className=cls;
  return node;
}
function icon(name) {
  const ns='http://www.w3.org/2000/svg', svg=document.createElementNS(ns,'svg'), path=document.createElementNS(ns,'path');
  svg.setAttribute('viewBox','0 0 24 24'); svg.setAttribute('aria-hidden','true');
  path.setAttribute('d',paths[name]); svg.append(path);
  return svg;
}
function button(name, label, action, cls='') {
  const node=el('button',label,cls);
  node.type='button';
  if(name) node.prepend(icon(name));
  node.onclick=()=>run(action);
  return node;
}
const localKey='baiyun.v1.';
function read(key, fallback) {
  try { return JSON.parse(localStorage.getItem(localKey+key)) ?? fallback; }
  catch { return fallback; }
}
function write(key, data) {
  try { localStorage.setItem(localKey+key,JSON.stringify(data)); }
  catch { toast('此设备无法保存数据'); }
}
const themes=matchMedia('(prefers-color-scheme: dark)');
function setTheme(theme) {
  document.documentElement.dataset.theme=theme || (themes.matches?'dark':'light');
}
setTheme(read('theme',null));
themes.onchange=()=>setTheme(read('theme',null));
const isDark=()=>document.documentElement.dataset.theme==='dark';
const engines={ '必应':'https://www.bing.com/search?q=', '百度':'https://www.baidu.com/s?wd=', 'Google':'https://www.google.com/search?q=', 'DuckDuckGo':'https://duckduckgo.com/?q=' };
let engine=Object.hasOwn(engines,read('engine','')) ? read('engine') : '必应';
const frame=$('frame'), panel=$('panel'), contents=$('contents'), address=$('url');
const onHome=()=>!$('home').hidden;
let state={tabs:[],active:''}, generation=0, polling=false, loadTimer=0, noticeTimer=0;
let idleSince=Date.now(), failures=0, busy=0, lastHistory='', revision=0;
let marks=read('marks',[]), historyList=read('history',[]);
const active=()=>state.tabs.find(t=>t.id===state.active);
const blank=t=>!t?.url || t.url==='about:blank' || t.url==='chrome://newtab/';
const title=t=>blank(t)?'主页':t.title||t.url;
const website=url=>/^https?:\/\//i.test(url);
function toast(text) {
  clearTimeout(noticeTimer);
  const target=panel.open ? panel : document.body;
  target.append($('message'));
  $('message').textContent=text;
  $('message').hidden=false;
  noticeTimer=setTimeout(()=>$('message').hidden=true,3200);
}
function run(action) {
  Promise.resolve().then(action).catch(e=>{if(e.name!=='AbortError' && !e.login) toast(e.message||'操作失败');});
}
function lock() {
  generation++; revision++; clearTimeout(loadTimer);
  state={tabs:[],active:''}; lastHistory='';
  frame.removeAttribute('src'); address.value=''; $('query').value='';
  if(panel.open) panel.close();
  contents.replaceChildren(); $('shortcuts').replaceChildren();
  $('welcome').hidden=false; $('shell').hidden=true;
  document.title='白云浏览器';
}
async function request(path,data) {
  const auth=generation;
  const abort=new AbortController(), timer=setTimeout(()=>abort.abort(),30000);
  try {
    const response=await fetch(path,{method:'POST',headers:{'Content-Type':'application/json'},cache:'no-store',body:JSON.stringify(data),signal:abort.signal});
    if(auth!==generation) throw new DOMException('已退出','AbortError');
    const result=await response.json().catch(()=>null);
    if(response.status===401 && path!=='/api/login') {
      lock(); throw Object.assign(new Error('请重新登录'),{login:true});
    }
    if(!response.ok || !result || result.error) throw new Error(result?.error||'暂时无法访问浏览器');
    return result;
  } finally {clearTimeout(timer);}
}
const call=(op,args={})=>request('/api/call',{op,...args});
function paint(t) {
  const home=blank(t);
  $('home').hidden=!home; $('remote').hidden=home;
  if(home) frame.removeAttribute('src');
  if(document.activeElement!==address) address.value=home?'':t.url;
  $('address').classList.toggle('private',!!t?.private);
  $('address').querySelector('[data-do="address"]').replaceChildren(icon(t?.private?'private':'search'));
  document.querySelector('[data-do="reload"]').hidden=home;
  document.title=home?'白云浏览器':(t.private?'隐身标签页':title(t))+' · 白云浏览器';
  const context=$('context'), keyboard=!home && matchMedia('(pointer:coarse)').matches;
  context.dataset.do=keyboard?'keyboard':'agent';
  context.setAttribute('aria-label',keyboard?'输入文字':'连接 Agent');
  context.title=context.getAttribute('aria-label');
  context.replaceChildren(icon(keyboard?'keyboard':'agent'));
  document.querySelectorAll('.count').forEach(n=>n.replaceChildren(el('span',String(state.tabs.length||1))));
  if(home) shortcuts();
}
function applyState(data) {
  const kernel=$('kernel');
  kernel.hidden=!data.engine || data.engine.state==='ready';
  if(!kernel.hidden) {
    if(data.engine.state==='failed') {
      kernel.replaceChildren(el('span',data.engine.error),button(null,'重试',async()=>{
        await call('retryEngine'); lastSync=0; schedule();
      }));
    } else kernel.textContent='首次运行，正在安装浏览器内核（约 126 MiB），完成后即可浏览。';
  }
  // CDP target enumeration has no stable order. Keep shortcuts tied to the visible tab order.
  const positions=new Map(state.tabs.map((t,i)=>[t.id,i]));
  data.tabs.sort((a,b)=>(positions.get(a.id)??Infinity)-(positions.get(b.id)??Infinity));
  const changed=state.active!==data.active || active()?.url!==data.tabs.find(t=>t.id===data.active)?.url;
  state=data;
  recordingBadge.hidden=!data.recording;
  if(data.recording)recordingBadge.textContent=(data.recording.paused?'Ⅱ 暂停':'● 录制')+' '+Math.floor(data.recording.ms/1000)+'s';
  if(changed) frame.removeAttribute('src');
  paint(active());
  $('waiting').hidden=!!frame.getAttribute('src');
}
function shortcuts(){
  $('shortcuts').replaceChildren();
  if(active()?.private) return;
  for(const item of marks.slice(0,4)) {
    const link=button(null,'',()=>navigate(item.url));
    link.append(el('b',title(item).slice(0,1).toUpperCase()),el('span',title(item)));
    link.title=title(item); $('shortcuts').append(link);
  }
}
function history(t) {
  if(!t || blank(t) || t.private || !website(t.url) || !read('record',true) || lastHistory===t.url) return;
  lastHistory=t.url;
  historyList=[{url:t.url,title:t.title,time:Date.now()},...historyList.filter(x=>x.url!==t.url)].slice(0,200);
  write('history',historyList);
}
function schedule(delay=0){
  clearTimeout(loadTimer);
  loadTimer=setTimeout(loop,delay);
}
let lastSync=0, navigationUntil=0;
async function loop() {
  if(document.hidden || $('shell').hidden) return;
  if(busy || polling) return schedule(180);
  polling=true;
  const at=revision;
  try {
    if(Date.now()-lastSync>4000 || Date.now()<navigationUntil) {
      const fresh=await call('state');
      if(at!==revision) return;
      applyState(fresh);
      if(!onHome()) navigationUntil=0;
      lastSync=Date.now();
    }
    if(!onHome() && !panel.open && Date.now()-idleSince<120000) {
      const shot=await call('frame',{stamp:frame.hasAttribute('src')?frame.dataset.stamp:''});
      if(at!==revision || !active() || shot.id!==state.active) {lastSync=0;return;}
      if(shot.url!==active().url || shot.title!==active().title) {
        Object.assign(active(),{url:shot.url,title:shot.title}); paint(active());
      }
      if(!onHome()) {
        if(shot.image){frame.dataset.stamp=shot.stamp||'';frame.src='data:image/jpeg;base64,'+shot.image;}
        $('waiting').hidden=true;
        history(active());
      }
    }
    failures=0;
  } catch(e) {
    if(!e.login && e.name!=='AbortError' && failures++===0) toast('连接中断，正在重试');
    lastSync=0;
  } finally {
    polling=false;
    const age=Date.now()-idleSince;
    if(!$('shell').hidden) schedule(failures?3000:Date.now()<navigationUntil?240:panel.open || onHome() || age>120000?4000:age>10000?1400:age>3000?530:150);
  }
}
function wake(){
  const age=Date.now()-idleSince;
  idleSince=Date.now();
  if(age>2000) schedule();
}
async function action(op,args={}){
  if(panel.open) panel.close();
  const here=++revision;
  busy++; wake();
  if(['navigate','new','incognito','reload','switch','back','forward'].includes(op)) $('waiting').hidden=false;
  try {
    if(!active() && ['navigate','new','incognito'].includes(op)) await resize();
    await call(op,args);
    const fresh=await call('state');
    if(here!==revision) return;
    applyState(fresh); lastSync=Date.now();
    // Page.navigate resolves before the first document commits.
    navigationUntil=onHome() && (website(args.url??'') || ['back','forward'].includes(op)) ? Date.now()+5000 : 0;
    if(!onHome()) frame.focus({preventScroll:true});
  } finally {
    busy--; $('waiting').hidden=!!frame.getAttribute('src');
    schedule();
  }
}
function toUrl(text){
  text=text.trim();
  if(!text || text==='about:blank') return 'about:blank';
  if(website(text)) {
    try { return new URL(text).href; } catch { throw new Error('网址格式有误'); }
  }
  if(/^(?:localhost|\[[a-f\d:]+\]|[^\s./?#:]+(?:\.[^\s./?#:]+)+)(?::\d+)?(?:[/?#]|$)/i.test(text)) return 'https://'+text;
  return engines[engine]+encodeURIComponent(text);
}
async function navigate(url) {
  if(!website(url) && url!=='about:blank') throw new Error('仅支持 HTTP 或 HTTPS 地址');
  if(!active() && url==='about:blank') { panel.close(); return; }
  await action(active()?'navigate':'new',{url});
}
function bindForm(form,input){
  $(form).onsubmit=e=>{
    e.preventDefault();
    const text=input.value.trim();
    if(!text) return;
    if(state.engine && state.engine.state!=='ready'){toast(state.engine.error||'内核安装中，请稍候');return;}
    input.blur(); input.value='';
    run(()=>navigate(toUrl(text)));
  };
}
bindForm('address',address); bindForm('searchbar',$('query'));
address.onfocus=()=>address.select();
address.onblur=()=>address.value=blank(active())?'':active().url;
function reveal() {
  const node=$('password'), hidden=node.type==='password';
  node.type=hidden?'text':'password';
  const toggle=document.querySelector('[data-do="reveal"]');
  toggle.replaceChildren(icon(hidden?'eyeOff':'eye'));
  toggle.setAttribute('aria-label',hidden?'隐藏密码':'显示密码');
}
async function start(){
  const fresh=await call('state');
  $('welcome').hidden=true; $('shell').hidden=false;
  applyState(fresh); lastSync=Date.now(); failures=0;
  wake(); schedule();
}
$('login').onsubmit=async e=>{
  e.preventDefault();
  const submit=$('login').querySelector('button[type="submit"]');
  submit.disabled=true;
  $('loginError').textContent='';
  try{
    await request('/api/login',{password:$('password').value});
    $('password').value='';
    if($('password').type==='text') reveal();
    await start();
  } catch(e) { $('loginError').textContent=e.name==='AbortError'?'连接超时，请重试':e.message; }
  finally {submit.disabled=false;}
};

function openPanel(heading, menu=false) {
  $('heading').textContent=heading;
  panel.classList.toggle('menu',menu);
  panel.setAttribute('aria-label',heading);
  contents.replaceChildren();
  if(!panel.open) panel.showModal();
  contents.scrollTop=0;
}
panel.addEventListener('click',e=>{
  if(e.target!==panel) return;
  const r=panel.getBoundingClientRect();
  if(e.clientX<r.left || e.clientX>r.right || e.clientY<r.top || e.clientY>r.bottom) panel.close();
});
panel.onclose=()=>{
  if(panel.open) return;
  document.body.append($('message'));
  contents.replaceChildren();
  if(!$('shell').hidden) {wake();schedule();}
};
function confirmAction(label, prompt, action) {
  openPanel(label);
  contents.append(el('p',prompt),button(null,label,async()=>{panel.close();await action();},'primary'));
}
function list(type) {
  const tabs=type==='tabs', saved=type==='marks';
  const lines=tabs?state.tabs:saved?marks:historyList;
  openPanel(tabs?'标签页':saved?'书签':'历史记录');
  if(tabs) contents.append(button('plus','新建标签页',()=>action('new',{url:'about:blank'}),'wide'));
  if(!lines.length) contents.append(el('p',tabs?'当前没有打开的标签页':saved?'还没有添加书签':'此设备还没有浏览记录','empty'));
  lines.forEach((item,i)=>{
    const row=el('div',null,'row');
    const chosen=tabs && item.id===state.active;
    const link=button(item.private?'private':saved?'star':tabs?'note':'history','',()=>tabs?action('switch',{id:item.id}):navigate(item.url),chosen?'chosen':'');
    const label=el('span',title(item));
    if(!blank(item)) label.append(el('small',(item.time?new Date(item.time).toLocaleDateString()+' · ':'')+item.url));
    link.append(label);
    const remove=button('close','',async()=>{
      if(tabs){await action('close',{id:item.id}); if(state.tabs.length) list(type);}
      else{lines.splice(i,1); write(type,lines); shortcuts();list(type);}
    });
    remove.setAttribute('aria-label',(tabs?'关闭':'移除')+title(item));
    row.append(link,remove); contents.append(row);
  });
  if(type==='history' && lines.length) contents.append(button('trash','清空历史记录',()=>confirmAction('清空记录','清除此设备上保存的访问记录？不会清除服务器中的网站登录。',()=>{
    historyList=[];write('history',[]);
  }),'wide danger'));
}
function mark(){
  const t=active(), remove=marks.some(s=>s.url===t.url);
  marks=remove?marks.filter(s=>s.url!==t.url):[{url:t.url,title:t.title},...marks];
  write('marks',marks); panel.close(); shortcuts(); toast(remove?'已移除书签':'已添加到书签');
}
function enginePanel(){
  openPanel('搜索引擎');
  for(const name of Object.keys(engines)) contents.append(button(name===engine?'check':'search',name,()=>{
    engine=name; write('engine',engine); panel.close(); $('query').focus();
  },'wide'));
}
function settings(){
  openPanel('设置');
  const log=read('record',true), auto=read('auto',true);
  contents.append(
    button('search','搜索引擎 · '+engine,enginePanel,'wide'),
    button('history','在此设备记录历史 · '+(log?'开':'关'),()=>{write('record',!log);settings();},'wide'),
    button('monitor','自动匹配显示区域 · '+(auto?'开':'关'),async()=>{
      write('auto',!auto); settings();
      if(!auto && active()) await resize();
    },'wide'),
    button('sun','外观跟随系统',()=>{setTheme(null);write('theme',null);panel.close();},'wide'),
    button('agent','连接 Agent',agent,'wide'),
    button('keyboard','快捷键',shortcutHelp,'wide'),
    button('logout','退出登录',logout,'wide danger'),
    el('p','书签和历史保存在当前设备，退出登录后仍保留。隐身页面不会写入此历史列表。'));
}
function agent() {
  openPanel('连接 Agent');
  const url=location.origin+'/mcp';
  contents.append(el('p','在支持 MCP 的客户端中填写服务地址。'),el('code',url),
    button('copy','复制地址',()=>copy(url),'wide'),
    el('p','在客户端的安全设置中填入服务器配置的 BROWSER_TOKEN，使用 Bearer 认证。请勿将令牌发到聊天中。'),
    el('code','Authorization: Bearer <BROWSER_TOKEN>'),
    el('p','Agent 与你共用浏览器。仅授权可信客户端，操作前确认当前标签和登录账号。'));
}
async function logout(){
  await request('/api/logout',{});
  lock();
}
async function copy(text) {
  if(navigator.clipboard && window.isSecureContext) {
    await navigator.clipboard.writeText(text);
    panel.close(); toast('已复制');
  } else {
    openPanel('选择并复制'); contents.append(el('code',text));
  }
}
function share() {
  const t=active();
  return navigator.share?navigator.share({title:title(t),url:t.url}):copy(t.url);
}
function download(text,name) {
  const a=el('a');
  a.href=URL.createObjectURL(new Blob([text],{type:'text/plain;charset=utf-8'}));
  a.download=name; a.click(); setTimeout(()=>URL.revokeObjectURL(a.href),30000);
}
async function saveShot() {
  const a=el('a'); a.href='data:image/png;base64,'+(await call('png')).image; a.download='browser-'+Date.now()+'.png';
  a.click(); panel.close();
}
async function textPanel(save=false){
  const id=state.active, generationAt=generation, result=await call('text');
  if(generationAt!==generation || id!==state.active) return;
  const text=result.text || '';
  if(!text.trim()) {toast('此页没有可读取的文字'); return;}
  if(save) {download(text,'page-'+Date.now()+'.txt');panel.close();return;}
  openPanel('页面文字');
  contents.append(button('copy','复制文字',()=>copy(text),'wide'),el('pre',text));
}
function inputPanel(find=false) {
  openPanel(find?'页内查找':'输入文字');
  const input=el('textarea');
  input.rows=find?1:3; input.autocomplete='off'; input.spellcheck=false;
  input.placeholder=find?'查找内容':'先点击网页中的输入框，再输入文字';
  const submit=button(null,find?'查找':'输入到网页',async()=>{
    if(!input.value) return;
    if(find) {const result=await call('find',{text:input.value}); panel.close(); if(result.text==='false')toast('未找到匹配内容');}
    else {await send('type',{text:input.value}); input.value='';panel.close();}
    schedule();
  },'primary');
  input.onkeydown=e=>{
    if(e.key==='Enter' && !e.shiftKey && !e.isComposing) {e.preventDefault();submit.click();}
  };
  contents.append(input,submit);
  if(!find){
    const row=el('div',null,'keys');
    for (const [label,key] of [['退格','Backspace'],['换栏','Tab'],['取消','Escape'],['回车','Enter']]) {
      row.append(button(null,label,async()=>{await send('key',{key}); panel.close();}));
    }
    contents.append(row);
  }
  input.focus();
}
function menu(pageIndex=0) {
  const t=active(), can=!blank(t), link=can && website(t.url);
  const dark=isDark(), saved=marks.some(s=>s.url===t?.url);
  const items=[
    [dark?'sun':'moon',dark?'日间模式':'夜间模式',()=>{const theme=dark?'light':'dark';setTheme(theme);write('theme',theme);panel.close();}],
    ['star','书签',()=>list('marks')],['history','历史',()=>list('history')],
    ['download','文件',filesPanel],
    ['private','隐身',()=>action('incognito',{url:'about:blank'})],
    ['share',navigator.share?'分享':'复制链接',share,link],
    ['mark',saved?'移除书签':'添加书签',mark,link && !t?.private],
    [state.mobile?'monitor':'phone',state.mobile?'电脑模式':'手机模式',()=>viewport(!state.mobile),!!t],
    ['toolbox','教程录制',studio],['settings','设置',settings],
    ['find','页内查找',()=>inputPanel(true),can], ['note','保存文本',()=>textPanel(true),can],
    ['read','页面文字',()=>textPanel(),can],['copy','复制网址',()=>copy(t.url),link],
    ['keyboard','键盘输入',()=>inputPanel(),can],
    ['full',document.fullscreenElement?'退出全屏':'全屏',async()=>{
      panel.close(); if(document.fullscreenElement) await document.exitFullscreen(); else await document.documentElement.requestFullscreen();
    },!!document.fullscreenEnabled],
    ['top','回到顶部',()=>{panel.close();return send('scroll',{x:40,y:40,dx:0,dy:-10000});},can],
    ['reload','刷新网页',()=>action('reload'),can],['search','搜索引擎',enginePanel],
    ['keyboard','快捷键',shortcutHelp],
    ['plus','新建标签',()=>action('new',{url:'about:blank'})],['home','回到主页',()=>navigate('about:blank')],
    ['back','后退',()=>action('back'),!!t],['forward','前进',()=>action('forward'),!!t],
    ['close','关闭标签',()=>action('close',{id:state.active}),!!t],
    ['fix','适配屏幕',()=>viewport(matchMedia('(max-width:760px)').matches),!!t],
    ['trash','清空历史',()=>confirmAction('清空历史','仅移除此设备的历史记录，已登录的网站不会退出。',()=>{historyList=[];write('history',[]);}),historyList.length>0],
    ['sleep','休眠',()=>confirmAction('休眠','关闭全部远程标签并释放浏览器内存。未保存的内容会丢失，Agent 的操作也会中断。',()=>action('sleep')),!!t],
    ['agent','连接 Agent',agent],['logout','退出登录',logout]
  ];
  openPanel('菜单',true);
  const pages=el('div'), dots=el('div');
  pages.id='pages'; dots.id='dots';
  const mobile=matchMedia('(prefers-reduced-motion: reduce)').matches;
  function showPage(index){pages.scrollTo({left:pages.clientWidth*index,behavior:mobile?'instant':'smooth'});}
  function sync(){
    const current=Math.round(pages.scrollLeft/pages.clientWidth);
    Array.from(dots.children).forEach((dot,i)=>dot.setAttribute('aria-current',String(i===current)));
  }
  for(let i=0;i<3;i++){
    const page=el('div',null,'page');
    items.slice(i*10,i*10+10).forEach(([name,label,fn,enabled=true])=>{
      const btn=button(name,label,fn);btn.disabled=!enabled;page.append(btn);
    });
    const dot=button(null,'',()=>showPage(i));
    dot.setAttribute('aria-label','菜单第 '+(i+1)+' 页');
    pages.append(page);dots.append(dot);
  }
  const fold=button('forward','',()=>panel.close());fold.id='fold';fold.setAttribute('aria-label','收起菜单');
  contents.append(pages,dots,fold);
  pages.onscroll=sync;
  pages.scrollLeft=pages.clientWidth*pageIndex; sync();
}

const smallScreen=matchMedia('(max-width:760px)');
async function viewport(mobile,fit=false) {
  const box=$('remote').hidden?$('home'):$('remote');
  const fitted=fit || mobile===smallScreen.matches;
  const width=fitted?box.clientWidth:mobile?390:1280;
  const height=fitted?box.clientHeight:mobile?844:800;
  if(panel.open) panel.close();
  if(!width||!height) return;
  await call('viewport',{width,height,mobile});
  Object.assign(state,{width,height,mobile});
  wake();schedule();
}
async function resize(){
  if(state.recording || $('shell').hidden || panel.open || !read('auto',true)) return;
  await viewport(smallScreen.matches,true);
}
let resizeTimer;
window.addEventListener('resize',()=>{
  clearTimeout(resizeTimer);
  resizeTimer=setTimeout(()=>run(resize),350);
});
document.addEventListener('visibilitychange',()=>{
  if(!document.hidden && !$('shell').hidden){lastSync=0;wake();schedule();}
});
const commands={
  reveal,
  address:()=>address.focus(),
  home:()=>navigate('about:blank'),
  back:()=>active()?action('back'):null,
  forward:()=>active()?action('forward'):null,
  reload:()=>action('reload'),
  engine:enginePanel,
  keyboard:()=>inputPanel(),
  agent,
  tabs:()=>list('tabs'),
  menu:()=>menu(),
  dismiss:()=>panel.close()
};
for(const btn of document.querySelectorAll('[data-icon]')) btn.append(icon(btn.dataset.icon));
for(const btn of document.querySelectorAll('[data-do]')){
  btn.onclick=()=>run(commands[btn.dataset.do]);
  btn.title=btn.getAttribute('aria-label');
}

// Serialize input and discard any events queued for an obsolete tab.
let chain=Promise.resolve();
function send(op,args) {
  const rev=revision,id=state.active,auth=generation;
  wake();
  const task=chain.then(async()=>{
    if(auth!==generation || rev!==revision || !id || id!==state.active) return;
    await call(op,args);
    if(op!=='move') schedule(30);
  });
  chain=task.catch(()=>{});
  return task;
}
function coordinates(e) {
  const box=frame.getBoundingClientRect();
  const width=frame.naturalWidth || state.width, height=frame.naturalHeight || state.height;
  const ratio=Math.min(box.width/width,box.height/height);
  const x=(e.clientX-box.left-(box.width-width*ratio)/2)/ratio;
  const y=(e.clientY-box.top-(box.height-height*ratio)/2)/ratio;
  if(x<0 || y<0 || x>=width || y>=height) return;
  return {x:Math.floor(x),y:Math.floor(y)};
}
let drag=null,lastHover=0,scrollJob=null;
function scroll(point,dx,dy) {
  if(!scrollJob) {
    scrollJob={...point,dx:0,dy:0,id:state.active};
    setTimeout(()=>{
      const {id,...args}=scrollJob;
      scrollJob=null;
      if(id===state.active && (args.dx||args.dy))run(()=>send('scroll',args));
    },55);
  }
  scrollJob.dx+=Math.round(dx);scrollJob.dy+=Math.round(dy);
}
frame.onwheel=e=>{
  e.preventDefault();
  const point=coordinates(e), scale=e.deltaMode===1?16:e.deltaMode===2?frame.clientHeight:1;
  if(point) scroll(point,e.deltaX*scale,e.deltaY*scale);
};
frame.onpointerdown=e=>{
  const point=coordinates(e);
  if(!point || e.button!==0 || !e.isPrimary) return;
  frame.focus({preventScroll:true});
  frame.setPointerCapture(e.pointerId);
  drag={...point,id:e.pointerId,page:state.active,moved:false};
};
frame.onpointermove=e=>{
  const point=coordinates(e);
  if(!point || !e.isPrimary) return;
  if(!drag) {
    if(e.pointerType==='mouse' && Date.now()-lastHover>100) {
      lastHover=Date.now();run(()=>send('move',point));
    }
    return;
  }
  if(drag.id!==e.pointerId || drag.page!==state.active) return;
  const dx=drag.x-point.x,dy=drag.y-point.y;
  if(!drag.moved && Math.abs(dx)+Math.abs(dy)<5) return;
  drag.moved=true;
  scroll(point,dx,dy);
  Object.assign(drag,point);
};
frame.onpointerup=e=>{
  if(drag?.id!==e.pointerId)return;
  const point=coordinates(e);
  if(point && !drag.moved && drag.page===state.active) run(()=>send('click',point));
  drag=null;
};
frame.onpointercancel=()=>drag=null;
frame.onkeydown=e=>{
  if(e.ctrlKey||e.altKey||e.metaKey||e.isComposing)return;
  if(e.key.length===1){e.preventDefault();run(()=>send('type',{text:e.key}));}
  else if(/^(Enter|Tab|Escape|Backspace|Delete|ArrowUp|ArrowDown|ArrowLeft|ArrowRight|Home|End|PageUp|PageDown)$/.test(e.key)){
    e.preventDefault(); run(()=>send('key',{key:e.key}));
  }
};
frame.onpaste=e=>{
  const text=e.clipboardData?.getData('text/plain');
  if(text){e.preventDefault();run(()=>send('type',{text}));}
};
const shortcutsByCode={
  KeyL:['L','编辑网址',()=>{address.focus();address.select();}],
  KeyT:['T','新建标签页',()=>action('new',{url:'about:blank'})],
  ArrowLeft:['←','后退',commands.back],
  ArrowRight:['→','前进',commands.forward],
  KeyR:['R','刷新',()=>active() && commands.reload()],
  KeyB:['B','书签',()=>list('marks')],
  KeyJ:['J','向下滚动',()=>!onHome() && send('scroll',{x:40,y:40,dx:0,dy:320})],
  KeyK:['K','向上滚动',()=>!onHome() && send('scroll',{x:40,y:40,dx:0,dy:-320})],
  Slash:['/','快捷键帮助',shortcutHelp]
};
function shortcutHelp(){
  openPanel('快捷键');
  for(const [key,label] of [...Object.values(shortcutsByCode),['1–9','按序切换标签页']]){
    const row=el('div',null,'shortcut');
    row.append(el('span',label),el('kbd','Alt + '+key)); contents.append(row);
  }
  contents.append(el('p','Mac 使用 Option 键。部分系统可能优先处理组合键。'));
}
document.addEventListener('keydown',e=>{
  if($('shell').hidden || panel.open || e.isComposing) return;
  if(e.key==='Escape' && document.activeElement===address) address.blur();
  if(!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
  let fn=shortcutsByCode[e.code]?.[2];
  if(/^Digit[1-9]$/.test(e.code)){
    const tab=state.tabs[Number(e.code[5])-1];
    if(tab) fn=()=>action('switch',{id:tab.id});
  }
  if(!fn) return;
  e.preventDefault();
  if(!busy && (!e.repeat || ['KeyJ','KeyK'].includes(e.code))) run(fn);
});
run(start);

const recordingBadge=button(null,'',async()=>{if(busy)return;applyState(await call('state'));studio();},'recBadge');
recordingBadge.hidden=true;
$('shell').append(recordingBadge);
function studio(){
  openPanel('教程录制');
  const rec=state.recording;
  const box=el('div',null,'studio');
  contents.append(box);
  if(rec){
    box.append(el('strong',(rec.paused?'已暂停':'正在录制')+' · '+state.width+' × '+state.height+' · '+rec.fps+' fps'),
      button(null,rec.paused?'继续录制':'暂停录制',()=>action(rec.paused?'resume':'pause'),'primary'),
      button(null,'结束并保存',async()=>{await action('stop');await filesPanel();},'wide'));
  }else if(active()&&!active().private&&!onHome()){
    const row=el('div',null,'sizes');
    const input=(label,val)=>{
      const node=el('input'); node.type='number';node.value=val;node.step=2;node.min=240;
      node.setAttribute('aria-label',label);return node;
    };
    const w=input('宽度',1440),h=input('高度',1080),fps=el('select');
    fps.setAttribute('aria-label','帧率');
    for(const n of [60,30])fps.add(new Option(n+' fps',n));
    row.append(w,el('span','×'),h,fps);
    const mask=el('input');mask.placeholder='遮挡区域（可选）　如 0,0,320,80';mask.setAttribute('aria-label','遮挡区域');
    const size=()=>{
      if(!w.checkValidity()||!h.checkValidity()||!w.value||!h.value||+w.value>2560||+h.value>2048)throw Error('宽高须为偶数，范围 240 至 2560 × 2048');
      return {width:+w.value,height:+h.value,mobile:false};
    };
    const opts=el('div',null,'guideOptions'),flags={};
    for(const [key,text] of Object.entries({pointer:'鼠标轨迹',ripple:'点击光圈',highlight:'元素高亮',typing:'逐字输入'})){
      const label=el('label'),check=el('input');check.type='checkbox';
      flags[key]=check.checked=read('guide.'+key,true);
      check.onchange=()=>{flags[key]=check.checked;write('guide.'+key,check.checked)};
      label.append(check,text);opts.append(label);
    }
    box.append(el('strong','网页画面 · 仅当前标签'),row,opts,mask,
      el('small','按左上角 x,y,宽,高填写，多处用分号隔开。遮挡只应用到视频。'),
      button(null,'开始录制',async()=>{
        await call('viewport',size());
        await action('record',{fps:+fps.value,mask:mask.value.trim(),...flags});
      },'primary'),
      button(null,'仅应用尺寸',()=>action('viewport',size()),'wide'));
  }else box.append(el('p','请先打开普通网页，再开始录制。'));
  box.append(el('small','录制需要服务器安装 FFmpeg。密码框会尝试隐藏，请用测试账号并在发布前检查画面。'),
    button('download','保存无损 PNG',saveShot,'wide'),button('toolbox','文件与录制结果',filesPanel,'wide'));
}
async function stage(file){
  if(!file.size||file.size>4294967296) throw Error('请选择非空且不超过 4 GiB 的文件');
  const auth=generation;
  for(let offset=0;offset<file.size;){
    const data=new Uint8Array(await file.slice(offset,offset+131072).arrayBuffer());
    let binary='';
    for(let i=0;i<data.length;i+=8192)binary+=String.fromCharCode(...data.subarray(i,i+8192));
    if(auth!==generation)throw new DOMException('已退出','AbortError');
    const result=await call('upload',{kind:'uploads',name:file.name,offset,data:btoa(binary),final:offset+data.length===file.size});
    offset=result.offset;toast('传至隔离区 '+Math.floor(100*offset/file.size)+'%');
  }
}
async function saveFile(item){
  const {kind,name,size}=item;
  if(!window.showSaveFilePicker&&size>134217728)throw Error('大文件请在支持文件保存对话框的桌面浏览器中导出');
  const auth=generation,parts=[];
  const writer=window.showSaveFilePicker?await (await showSaveFilePicker({suggestedName:name})).createWritable():null;
  try{
    for(let offset=0;offset<size;){
      if(auth!==generation)throw new DOMException('已退出','AbortError');
      const {data}=await call('readFile',{kind,name,offset});
      const bytes=Uint8Array.from(atob(data),c=>c.charCodeAt(0));
      if(!bytes.length)throw Error('源文件已变化');
      if(writer)await writer.write(bytes);else parts.push(bytes);
      offset+=bytes.length;
    }
    if(writer)await writer.close();else download(new Blob(parts),name);
  }catch(e){if(writer)await writer.abort();throw e;}
}
async function filesPanel(){
  const {files}=await call('files');
  applyState(await call('state'));
  openPanel('文件与录制结果');
  const pick=el('input');pick.type='file';pick.hidden=true;
  pick.onchange=()=>run(async()=>{if(pick.files.length){await stage(pick.files[0]);await filesPanel();}});
  const zone=button('plus','选择或拖入文件',()=>pick.click(),'wide zone');
  zone.ondragover=e=>e.preventDefault();
  zone.ondrop=e=>{e.preventDefault();const f=e.dataTransfer.files[0];if(f)run(async()=>{await stage(f);await filesPanel();});};
  contents.append(pick,zone,el('p','文件先保存在服务器隔离区。确认目标网站可信后，再发送到网页。'),
    button('download',state.downloads?'关闭网页下载':'允许普通标签下载',async()=>{await call('downloads',{enabled:!state.downloads});await filesPanel();},'wide'),
    button('reload','刷新文件列表',filesPanel,'wide'));
  for(const item of files){
    const {name,kind,size,partial}=item;
    const row=el('div',null,'fileRow');
    row.append(el('strong',name),el('small',({uploads:'上传',downloads:'下载',recordings:'录制'})[kind]+' · '+(size/1048576).toFixed(2)+' MiB'+(partial?' · 下载中':'')));
    if(kind==='downloads'&&!partial)row.append(button(null,'转为上传',async()=>{
      if(!confirm('已核实 '+name+' 的来源和内容？确认后复制到上传区，暂不发送给网站。'))return;
      await call('reuse',{name,confirmed:true});await filesPanel();toast('已复制到上传区');
    }));
    if(kind==='uploads'&&active()){
      row.append(button(null,'发到网页',()=>{
        const index=prompt('确认发送到 '+active().url.split('/').slice(0,3).join('/')+'？请填文件框序号，先主页面再同源弹窗，从 0 开始','0');
        if(index!==null&&/^\d+$/.test(index))return action('attach',{name,index:+index});
      }));
    }
    if(!partial)row.append(button(null,'保存',()=>saveFile(item)),button(null,'移除',async()=>{
      if(confirm('从服务器移除 '+name+'？')){await call('removeFile',{kind,name});await filesPanel();}
    }));
    contents.append(row);
  }
}
