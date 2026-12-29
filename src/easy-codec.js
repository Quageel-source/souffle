// YouTube sends VP9 or AV1 by default. A graphics chip that cannot decode them leaves all the work to the processor, which stutters when it is small.
// Souffle asks the engine first: only the formats this computer has no help for are declined, and the player then picks H.264, which nearly every chip decodes.
(()=>{ const S=globalThis.MediaSource, M=navigator.mediaCapabilities, cle=Symbol.for('souffle.codec'); if(!/(^|\.)youtube(-nocookie)?\.com$/.test(location.hostname)||!S||!M||window[cle]) return;
const lourds=new Set, genre=t=>/vp0?9/i.test(t)?'vp9':/av01/i.test(t)?'av1':'';
const voit=(n,type)=>M.decodingInfo({type:'media-source',video:{contentType:type,width:1920,height:1080,bitrate:4e6,framerate:30}}).then(r=>{ if(!r.supported||!r.powerEfficient) lourds.add(n) }).catch(()=>{});
const peut=S.isTypeSupported.bind(S); if(!peut('video/mp4; codecs="avc1.640028"')) return; // nothing to fall back on
S.isTypeSupported=t=>!lourds.has(genre(String(t)))&&peut(t);
const joue=HTMLMediaElement.prototype.canPlayType; HTMLMediaElement.prototype.canPlayType=function(t){ return lourds.has(genre(String(t)))?'':joue.call(this,t) };
Object.defineProperty(window,cle,{value:Promise.all([voit('vp9','video/webm; codecs="vp09.00.40.08"'),voit('av1','video/mp4; codecs="av01.0.08M.08"')]).then(()=>[...lourds])}) })();
