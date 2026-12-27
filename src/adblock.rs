//! Bloqueur : refuse les requêtes vers les régies et traceurs connus.
const HOSTS: &str = "doubleclick.net googlesyndication.com googleadservices.com google-analytics.com googletagmanager.com googletagservices.com adservice.google.com adnxs.com adsrvr.org criteo.com criteo.net taboola.com outbrain.com pubmatic.com rubiconproject.com openx.net casalemedia.com smartadserver.com amazon-adsystem.com scorecardresearch.com quantserve.com quantcount.com hotjar.com hotjar.io mouseflow.com fullstory.com segment.io segment.com mixpanel.com amplitude.com chartbeat.com chartbeat.net newrelic.com nr-data.net bat.bing.com clarity.ms connect.facebook.net facebook.net ads-twitter.com analytics.twitter.com ads.linkedin.com snap.licdn.com px.ads.linkedin.com analytics.tiktok.com ads.pinterest.com ct.pinterest.com teads.tv yieldmo.com 3lift.com sharethrough.com indexww.com bidswitch.net moatads.com adform.net adition.com zedo.com adroll.com bluekai.com demdex.net everesttech.net omtrdc.net krxd.net rlcdn.com tapad.com mathtag.com agkn.com exelator.com crwdcntrl.net eyeota.net id5-sync.com liadm.com contextweb.com lijit.com sovrn.com gumgum.com spotxchange.com spotx.tv tremorhub.com advertising.com adtechus.com yieldlab.net improvedigital.com stickyadstv.com freewheel.tv innovid.com serving-sys.com flashtalking.com adsafeprotected.com doubleverify.com ligatus.com plista.com mgid.com revcontent.com propellerads.com popads.net exoclick.com juicyads.com trafficjunky.net optimizely.com crazyegg.com kissmetrics.com matomo.cloud xiti.com at-o.net weborama.fr weborama.com eulerian.net acpm.fr wysistat.com commander1.com tagcommander.com trustcommander.net didomi.io consensu.org cookielaw.org onetrust.com privacy-mgmt.com sp-prod.net pushwoosh.com onesignal.com pushengage.com branch.io app-measurement.com appsflyer.com adjust.com bugsnag.com sentry-cdn.com statcounter.com histats.com addthis.com sharethis.com disqusads.com zemanta.com permutive.com permutive.app piano.io tinypass.com cxense.com";
pub fn blocked(host: &str) -> bool {
    use std::{collections::HashSet, sync::OnceLock};
    static S: OnceLock<HashSet<&str>> = OnceLock::new();
    let s = S.get_or_init(|| HOSTS.split(' ').collect());
    let mut h = host;
    loop {
        if s.contains(h) { return true }
        match h.find('.') { Some(i) => h = &h[i + 1..], None => return false }
    }
}
