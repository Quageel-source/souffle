// Isolated world. Tells Souffle the class and id names it meets, and hides those it recognizes as ads.
(() => {
  const feuille = new CSSStyleSheet, vus = new Set, vides = new Set, listes = new Set; let lot = [], attend = 0;
  const pose = () => { const l = document.adoptedStyleSheets; if (!l.includes(feuille)) document.adoptedStyleSheets = [...l, feuille] };
  globalThis.souffleVoile = l => { for (const s of l) try { feuille.insertRule(s + '{display:none!important}', feuille.cssRules.length) } catch { } pose() };
  // Frames and images already refused by the firewall: their empty box goes too
  const ferme = e => { if (vides.has(e.src)) e.style.setProperty('display', 'none', 'important') };
  globalThis.souffleVide = l => { for (const u of l) vides.add(u); document.querySelectorAll('iframe,img').forEach(ferme) };
  const note = s => { if (s.length > 2 && s.length < 80 && !vus.has(s) && vus.size < 20000) { vus.add(s); lot.push(s) } };
  const lit = e => { if (e.id && typeof e.id === 'string') note('#' + e.id); const k = e.getAttribute('class'); if (k && !listes.has(k)) { if (listes.size < 20000) listes.add(k); for (const c of e.classList) note('.' + c) } if (vides.size && (e.tagName === 'IFRAME' || e.tagName === 'IMG')) ferme(e) };
  const dit = () => { attend = 0; pose(); while (lot.length) try { souffleGarde(JSON.stringify({ n: lot.splice(0, 500) })) } catch { return } };
  const va = n => { if (n.nodeType !== 1) return; lit(n); for (const e of n.getElementsByTagName('*')) lit(e); if (lot.length && !attend) attend = setTimeout(dit, 60) };
  new MutationObserver(l => { for (const m of l) for (const n of m.addedNodes) va(n) }).observe(document, { childList: true, subtree: true }); if (document.documentElement) va(document.documentElement);
})();
