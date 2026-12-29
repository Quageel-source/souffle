// Lighter video, when asked for: YouTube's own player is told to go no further than 720p, and lower still in a small frame.
// It only steps in when the player goes above that. A quality picked by hand is kept, and nothing is saved in the site's settings.
(()=>{ if(!/(^|\.)youtube(-nocookie)?\.com$/.test(location.hostname)||window[Symbol.for('souffle.video')]) return;
const L=['tiny','small','medium','large','hd720'],H=[144,240,360,480,720],K='yt-player-quality'; let on=true; const pris=new WeakMap();
const vise=p=>{ const c=Math.min(p.clientWidth,p.clientHeight)*devicePixelRatio*.8; const i=H.findIndex(h=>h>=c); return i<0?4:Math.max(i,2) };
const dit=(p,q)=>{ let a=null; try{a=localStorage.getItem(K)}catch{} p.setPlaybackQualityRange(q,q); const rend=()=>{ try{ a===null?localStorage.removeItem(K):localStorage.setItem(K,a) }catch{} }; rend(); setTimeout(rend,0) };
const voit=v=>{ const p=v.closest?.('.html5-video-player'); if(!on||!p||!p.setPlaybackQualityRange||!p.getPlaybackQuality||!p.clientWidth) return;
 const id=p.getVideoData?.()?.video_id||'', veut=p.getPreferredQuality?.()||'auto', d=pris.get(p), neuf=!d||d.id!==id;
 if(!neuf&&veut!==d.q) return; // changed by hand since
 const n=vise(p), l=p.getAvailableQualityLevels?.()||[], q=[...L.slice(0,n+1)].reverse().find(x=>l.includes(x)), va=L.indexOf(p.getPlaybackQuality());
 if(!q) return; if(neuf&&va>=0&&va<=n&&(veut==='auto'||L.includes(veut))||!neuf&&d.q===q){ if(neuf&&veut==='auto') pris.set(p,{id,q:'auto'}); return }
 if(!neuf&&d.q==='auto'&&va>=0&&va<=n) return; pris.set(p,{id,q}); dit(p,q) };
const tous=()=>document.querySelectorAll('video').forEach(voit); let t=0; const bientot=()=>{ clearTimeout(t); t=setTimeout(tous,400) };
for(const e of ['loadeddata','playing','resize']) document.addEventListener(e,e=>{ if(e.target instanceof HTMLVideoElement) voit(e.target) },true);
addEventListener('resize',bientot); document.addEventListener('fullscreenchange',bientot);
Object.defineProperty(window,Symbol.for('souffle.video'),{value:x=>{ on=x; if(x) tous(); else document.querySelectorAll('.html5-video-player').forEach(p=>{ const d=pris.get(p); if(d&&d.q!=='auto'&&p.getPreferredQuality?.()===d.q) dit(p,'auto'); pris.delete(p) }) }}); tous() })()
