(()=>{
 if(window!==top)return;
 const opt=/*OPTIONS*/{};
 const ctrl=new AbortController(), options={capture:true,signal:ctrl.signal};
 const dot=document.createElement('div'),css=document.createElement('style');
 css.textContent='input[type=password],input[type=email],input[type=tel],input[name*="token" i],input[name*="secret" i],input[name*="password" i],input[autocomplete=one-time-code],input[autocomplete=cc-number],input[autocomplete=cc-csc]{opacity:0!important}';
 dot.style.cssText='position:fixed;pointer-events:none;z-index:2147483647;width:14px;height:14px;border:2px solid white;border-radius:50%;background:#1671ed;box-shadow:0 1px 5px #0006;left:-30px;top:-30px;transition:left .08s,top .08s';
 function mount(){document.documentElement.append(css,dot)}
 if(document.documentElement)mount();else addEventListener('DOMContentLoaded',mount,options);
 function point(e){if(!opt.pointer)return;dot.style.left=e.clientX-9+'px';dot.style.top=e.clientY-9+'px'}
 addEventListener('mousemove',point,options);
 addEventListener('mousedown',e=>{
   point(e);
   if(opt.ripple){
     const ring=document.createElement('div');
     ring.style.cssText='position:fixed;pointer-events:none;z-index:2147483647;width:16px;height:16px;border:2px solid #1977ff;border-radius:50%;left:'+(e.clientX-10)+'px;top:'+(e.clientY-10)+'px';
     document.documentElement.append(ring);
     ring.animate([{transform:'scale(1)'},{transform:'scale(3)',opacity:0}],400).onfinish=()=>ring.remove();
   }
   if(!opt.highlight)return;
   const target=e.target.closest?.('button,a,input,label,[role=button]')||e.target;
   target.animate?.([{outline:'3px solid #1977ff'},{outline:'3px solid transparent'}],650);
 },options);
 addEventListener('baiyun-guide-off',()=>{ctrl.abort();css.remove();dot.remove()},options);
})();
