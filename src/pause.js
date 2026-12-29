// Runs out of the page's sight while another program is in front: endless animations stop where they are, and visible GIFs are covered by a still picture of themselves.
// Animations that end by themselves are left alone, so nothing stays half shown. Everything goes back as it was at the first sign of life.
globalThis.soufflePause??=(()=>{ let A=[],G=[],C=null;
const rend=()=>{ for(const [a,r] of A) try{ if(a.playbackRate===0) a.playbackRate=r }catch{} for(const [i,v,p] of G) v?i.style.setProperty('visibility',v,p):i.style.removeProperty('visibility'); C?.remove(); A=[]; G=[]; C=null; for(const e of E) removeEventListener(e,rend,true) };
const E=['scroll','wheel','pointerdown','keydown','resize'];
const fixe=i=>{ const r=i.getBoundingClientRect(), s=getComputedStyle(i); if(r.width<8||r.height<8||r.bottom<0||r.right<0||r.top>innerHeight||r.left>innerWidth||!i.complete||!i.naturalWidth) return;
 if(Math.abs(r.width-i.offsetWidth)>1||Math.abs(r.height-i.offsetHeight)>1) return; // turned or scaled: left alone
 const P=[[.5,.5],[.04,.5],[.96,.5],[.5,.04],[.5,.96]]; if(s.borderTopLeftRadius==='0px') P.push([.03,.03],[.97,.03],[.03,.97],[.97,.97]);
 for(const [a,b] of P){ const x=r.left+r.width*a, y=r.top+r.height*b; if(x>=0&&y>=0&&x<innerWidth&&y<innerHeight){ let e=document.elementFromPoint(x,y); while(e?.shadowRoot){ const f=e.shadowRoot.elementFromPoint(x,y); if(!f||f===e) break; e=f } if(e!==i) return } }
 const c=document.createElement('canvas'), k=Math.min(1,r.width*devicePixelRatio/i.naturalWidth); c.width=Math.max(1,i.naturalWidth*k); c.height=Math.max(1,i.naturalHeight*k); c.getContext('2d').drawImage(i,0,0,c.width,c.height);
 for(const p of ['object-fit','object-position','border','border-radius','padding','opacity','filter','background','box-sizing','box-shadow']) c.style.setProperty(p,s.getPropertyValue(p));
 Object.assign(c.style,{position:'absolute',left:r.left+scrollX+'px',top:r.top+scrollY+'px',width:s.width,height:s.height,margin:0,pointerEvents:'none'});
 if(!C){ C=document.createElement('souffle-pause'); C.style.cssText='all:initial;position:absolute;left:0;top:0;width:0;height:0;z-index:2147483647;pointer-events:none'; C.attachShadow({mode:'closed'}).append(C.boite=document.createElement('div')) }
 C.boite.append(c); G.push([i,i.style.getPropertyValue('visibility'),i.style.getPropertyPriority('visibility')]) };
return on=>{ rend(); if(!on) return 0; for(const a of document.getAnimations()) try{ if(a.playState==='running'&&a.playbackRate&&a.effect?.getTiming().iterations===Infinity){ A.push([a,a.playbackRate]); a.playbackRate=0 } }catch{}
 const L=[...document.images].filter(i=>/\.gif([?#&/]|$)|[?&/](format|fm|f)[=/_]gif|[?&]animated=true|\/\/[^/]*\b(giphy|tenor)\.com\//i.test(i.currentSrc)); for(const i of L.slice(0,200)){ if(G.length>=24) break; try{ fixe(i) }catch{} }
 if(C){ document.documentElement.append(C); const o=C.getBoundingClientRect(); C.style.left=-(o.left+scrollX)+'px'; C.style.top=-(o.top+scrollY)+'px'; for(const [i] of G) i.style.setProperty('visibility','hidden','important') }
 for(const e of E) addEventListener(e,rend,true); return A.length+G.length } })();
