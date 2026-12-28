//! Floating video: the engine shows the video of a page in a small window that stays above the others. The page is kept awake meanwhile.
//! A site that forbids it is respected.
use super::*; use super::plus::{cdp, Ev};
/// Largest video of the page, one that is playing first; also looks inside frames from the same site.
const FLOTTE: &str = "(async()=>{const seul=__SEUL__,L=[],D=[document];let cadre=false;for(let i=0;i<D.length&&i<40;i++){for(const v of D[i].querySelectorAll('video'))L.push(v);for(const f of D[i].querySelectorAll('iframe')){let d=null;try{d=f.contentDocument}catch{}if(d)D.push(d);else if(f.clientWidth>200)cadre=true}}for(const d of D)if(d.pictureInPictureElement){if(!seul)await d.exitPictureInPicture();return seul?'ok':'fin'}const joue=v=>!v.paused&&!v.ended,V=L.filter(v=>v.readyState>0&&v.videoWidth&&(!seul||joue(v)&&!v.muted&&v.volume>0)).sort((a,b)=>joue(b)-joue(a)||b.clientWidth*b.clientHeight-a.clientWidth*a.clientHeight),v=V[0];if(!v)return cadre?'cadre':'rien';if(!v.ownerDocument.pictureInPictureEnabled||v.disablePictureInPicture)return 'non';try{await v.requestPictureInPicture();return 'ok'}catch(e){return 'non'}})()";
const RENTRE: &str = "(async()=>{const D=[document];for(const f of document.querySelectorAll('iframe')){try{f.contentDocument&&D.push(f.contentDocument)}catch{}}for(const d of D)if(d.pictureInPictureElement)await d.exitPictureInPicture();return 'fin'})()";
const LA: &str = "(()=>{const D=[document];for(const f of document.querySelectorAll('iframe')){try{f.contentDocument&&D.push(f.contentDocument)}catch{}}return D.some(d=>d.pictureInPictureElement)?'ok':'parti'})()";
impl App {
    fn video_js(&self, id: u64, js: &str, seul: bool) { let Some(v) = self.ong.iter().find(|t| t.id == id).and_then(|t| t.vue.as_ref()) else { return }; cdp(&v.web, "Runtime.evaluate", serde_json::json!({ "expression": js, "userGesture": true, "awaitPromise": true, "returnByValue": true }), Box::new(move |r| { let s = r.and_then(|r| r["result"]["value"].as_str().map(String::from)).unwrap_or_else(|| "non".into()); envoie(Msg::Plus(Ev::Video(id, s, seul))) })) }
    /// Button, shortcut or menu: takes the video out, or puts it back.
    pub fn video_ordre(&mut self) { let id = self.act; if interne(&self.cur().url) || self.cur().vue.is_none() { return self.dire("Ouvre d’abord une page avec une vidéo") } self.video_js(id, &FLOTTE.replace("__SEUL__", "false"), false) }
    /// Page left while a video is playing with sound, if you asked for it.
    pub fn video_part(&mut self, id: u64) { if self.st.set.video_auto && self.pip.is_none() && self.ong.iter().any(|t| t.id == id && t.son == 1 && !interne(&t.url)) { self.video_js(id, &FLOTTE.replace("__SEUL__", "true"), true) } }
    /// Back on the page: the video returns to its place.
    pub fn video_revient(&mut self, id: u64) { if self.pip == Some(id) { self.video_js(id, RENTRE, true) } }
    /// Every few seconds: is the small window still there? If not, the page may sleep again.
    pub fn video_tic(&mut self, n: u32) { if let Some(i) = self.pip.filter(|_| n % 3 == 0) { if self.ong.iter().any(|t| t.id == i && t.vue.is_some()) { self.video_js(i, LA, true) } else { self.pip = None } } }
    pub fn video_dit(&mut self, id: u64, s: &str, seul: bool) {
        self.note(&format!("video {id} {s} {seul}"));
        match s { "ok" => self.pip = Some(id), _ if self.pip == Some(id) => { self.pip = None; if let Some(t) = self.t(id) { t.vu = Instant::now() } } _ => {} }
        if !seul { match s { "rien" => self.dire("Aucune vidéo en cours sur cette page"), "cadre" => self.dire("Vidéo intégrée d’un autre site : ouvre-la dans sa propre page"), "non" => self.dire("Ce site ne permet pas la vidéo flottante"), _ => {} } } self.sale = true
    }
}
