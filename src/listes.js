// YouTube garde des centaines de commentaires et de vignettes : seuls ceux proches de l'écran sont mis en page et dessinés.
(()=>{ if(self!==top||!/(^|\.)youtube\.com$/.test(location.hostname)) return;
const pose=()=>{ const s=document.createElement('style'); s.textContent='ytd-comment-thread-renderer,ytd-comment-replies-renderer,ytd-rich-item-renderer,ytd-video-renderer,ytd-compact-video-renderer,yt-lockup-view-model{content-visibility:auto;contain-intrinsic-size:auto 160px}'; (document.head||document.documentElement).append(s) };
document.head?pose():document.addEventListener('DOMContentLoaded',pose,{once:true}) })()
