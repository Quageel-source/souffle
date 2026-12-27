// YouTube keeps hundreds of comments and thumbnails: only those near the screen are laid out and drawn.
(()=>{ if(self!==top||!/(^|\.)youtube\.com$/.test(location.hostname)) return;
const pose=()=>{ const s=document.createElement('style'); s.textContent='ytd-comment-thread-renderer,ytd-comment-replies-renderer,ytd-rich-item-renderer,ytd-video-renderer,ytd-compact-video-renderer,yt-lockup-view-model{content-visibility:auto;contain-intrinsic-size:auto 160px}'; (document.head||document.documentElement).append(s) };
document.head?pose():document.addEventListener('DOMContentLoaded',pose,{once:true}) })()
