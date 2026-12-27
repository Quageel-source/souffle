// Isolated world: the page sees neither this code nor what it passes to Souffle.
(() => {
  if (self !== top || location.protocol !== 'https:') return;
  let dernier = '', attend = 0;
  const vu = e => { const r = e.getBoundingClientRect(); return r.width > 4 && r.height > 4 && getComputedStyle(e).visibility !== 'hidden' };
  const lit = () => {
    const p = [...document.querySelectorAll('input[type=password]')].filter(e => e.value && vu(e)), textes = z => [...z.querySelectorAll('input')].filter(e => /^(text|email|tel|)$/.test(e.getAttribute('type') || '') && e.value && vu(e));
    // Two-step sign-in: the user name comes before the password
    if (!p.length) { const u = textes(document).find(e => /username|email/.test(e.autocomplete) || /user|email|login|ident/i.test(e.name + e.id)); return u ? { u: u.value, p: '' } : null }
    // Password change: the new one, typed twice or announced as such
    const neuf = p.find(e => e.autocomplete === 'new-password') || p.find((e, i) => p.some((x, j) => j > i && x.value === e.value)), m = neuf || p[0];
    const u = textes(m.form || document).filter(e => e.compareDocumentPosition(p[0]) & 4).pop(); return { u: u ? u.value : '', p: m.value };
  };
  const dit = () => { const r = lit(); if (!r) return; const s = JSON.stringify({ h: location.hostname, ...r }); if (s === dernier || s.length > 3000) return; dernier = s; try { souffleGarde(s) } catch { } };
  // Creating an account or changing a password: Souffle can offer a strong one, once per page
  let offert = 0; const neufs = () => { const p = [...document.querySelectorAll('input[type=password]')].filter(e => vu(e) && !e.disabled && !e.readOnly), n = p.filter(e => e.autocomplete === 'new-password'); return n.length ? n : p.length > 1 && p.every(e => e.autocomplete !== 'current-password') ? p.slice(-2) : [] };
  addEventListener('focusin', e => { const n = neufs(); if (offert || !n.includes(e.target) || e.target.value) return; offert = 1; const m = Math.min(...n.map(e => e.maxLength > 0 ? e.maxLength : 99)); try { souffleGarde(JSON.stringify({ h: location.hostname, neuf: m })) } catch { } }, true);
  globalThis.souffleRemplit = v => { const n = neufs(); for (const e of n) { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, v); for (const t of ['input', 'change']) e.dispatchEvent(new Event(t, { bubbles: true })) } return n.length };
  addEventListener('submit', dit, true);
  addEventListener('keydown', e => { if (e.key === 'Enter' && e.target?.tagName === 'INPUT') dit() }, true);
  addEventListener('click', e => { const b = e.target?.closest?.('button,input[type=submit],input[type=button],[role=button],a'); if (b && e.isTrusted) { clearTimeout(attend); dit() } }, true);
})();
