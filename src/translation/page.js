// Lives in a world isolated from the page, which sees neither this code nor its variables.
globalThis.souffle ??= (() => {
  const SANS = /^(SCRIPT|STYLE|NOSCRIPT|TEXTAREA|INPUT|SELECT|OPTION|CODE|PRE|KBD|SAMP|SVG|MATH|IFRAME|OBJECT|CANVAS|VIDEO|AUDIO|TEMPLATE)$/i;
  const LIGNE = /^(inline|contents|ruby)/, vus = new WeakSet(), faits = [], blocs = [];
  const ech = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const deech = s => s.replace(/&(lt|gt|quot|amp|nbsp|#39|#(\d+));/g, (m, n, c) => c ? String.fromCodePoint(+c) : ({ lt: '<', gt: '>', quot: '"', amp: '&', nbsp: '\u00a0', '#39': "'" })[n]);
  const exclu = e => SANS.test(e.tagName) || e.isContentEditable || e.translate === false || e.classList.contains('notranslate');
  function ramasse() {
    const deja = blocs.length; let cur = null, base = null;
    const ferme = () => { if (cur && cur.n.some(x => /\p{L}{2}/u.test(x.nodeValue))) { cur.n.forEach(x => vus.add(x)); blocs.push(cur) } cur = null };
    const va = (e, b) => {
      for (const c of [...e.childNodes]) {
        if (blocs.length > 6000) return;
        if (c.nodeType === 3) { if (vus.has(c)) { ferme(); continue } if (!c.nodeValue.trim()) { if (cur && cur.b === b) cur.n.length && cur.esp.add(cur.n.length); continue } if (!cur || cur.b !== b) { ferme(); cur = { b, n: [], esp: new Set } } cur.n.push(c); continue }
        if (c.nodeType !== 1) continue;
        if (exclu(c)) { ferme(); continue }
        if (c.tagName === 'BR') { ferme(); continue }
        const d = getComputedStyle(c).display; if (d === 'none') continue;
        if (LIGNE.test(d)) va(c, b); else { ferme(); va(c, c); ferme() }
        if (c.shadowRoot) { ferme(); va(c.shadowRoot, c.shadowRoot); ferme() }
      }
    };
    va(document.body, document.body); ferme();
    const h = innerHeight, haut = b => { const e = b.n[0].parentElement, r = e ? e.getBoundingClientRect() : { top: 0, bottom: 0 }; return r.bottom < 0 ? 2 : r.top > h ? 1 : 0 };
    const neufs = blocs.slice(deja).map((b, i) => [haut(b), i + deja]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(x => x[1]);
    return neufs;
  }
  const texte = b => b.n.length === 1 ? ech(b.n[0].nodeValue.trim()) : b.n.map((n, i) => (b.esp.has(i) && i ? ' ' : '') + `<span i="${i}">${ech(n.nodeValue.replace(/\s+/g, ' '))}</span>`).join('');
  function lit(l) { return l.map(i => { const b = blocs[i], n = b.n.reduce((s, n) => s + n.nodeValue.length, 0); return n > 6000 || b.n.some(n => !n.isConnected) ? '' : texte(b) }) }
  // Original edges kept: the space between two pieces belongs to the page, not to the translation
  const bords = (o, s) => /^\s/.test(o) && !/^\s/.test(s) ? ' ' + s : s, borde = (o, s) => { s = bords(o, s); return /\s$/.test(o) && !/\s$/.test(s) ? s + ' ' : s };
  function pose(l, r) {
    l.forEach((i, k) => {
      const b = blocs[i], s = r[k]; if (!s || b.n.some(n => !n.isConnected)) return;
      const o = b.n.map(n => n.nodeValue); let v = [], ordre = [];
      if (b.n.length === 1) v[0] = borde(o[0], deech(s.trim()));
      else {
        const re = /<span i="(\d+)">([\s\S]*?)<\/span>|([^<]+)|<[^>]*>/g, m1 = []; let m;
        while (m = re.exec(s)) { if (m[1] !== undefined) { if (+m[1] < b.n.length) m1.push([+m[1], deech(m[2])]) } else if (m[3] && m1.length) m1[m1.length - 1][1] += deech(m[3]) }
        // Same piece returned in several places: the longest keeps its place, the others join their neighbor
        const long = {}; m1.forEach((x, j) => { if (!(x[0] in long) || x[1].trim().length > m1[long[x[0]]][1].trim().length) long[x[0]] = j });
        let tete = ''; m1.forEach((x, j) => { if (long[x[0]] !== j) { if (ordre.length) v[ordre[ordre.length - 1]] += x[1]; else tete += x[1]; return } v[x[0]] = tete + x[1]; tete = ''; ordre.push(x[0]) });
        if (!ordre.length) return; for (let j = 0; j < o.length; j++) v[j] = v[j] === undefined ? '' : v[j];
      }
      // When the sentence changes order, so do its pieces, if they sit side by side in the same parent
      let enf = null; const p = b.n[0].parentNode, seuls = b.n.map(n => { let e = n; while (e.parentNode && e.parentNode !== b.b) e = e.parentNode; return e.parentNode === b.b ? e : null });
      if (ordre.some((x, j) => j && x < ordre[j - 1]) && seuls.every(e => e) && new Set(seuls).size === seuls.length) { enf = [...b.b.childNodes]; const der = seuls[seuls.length - 1].nextSibling, suite = [...ordre, ...seuls.keys()].filter((x, j, a) => a.indexOf(x) === j); suite.forEach((x, j) => { if (j && !/^[\s,.;:!?)\]]/.test(v[x]) && !/\s$/.test(v[suite[j - 1]])) v[suite[j - 1]] += ' '; b.b.insertBefore(seuls[x], der) }) }
      faits.push({ b, o, enf }); b.n.forEach((n, j) => { n.nodeValue = v[j] }); void p;
    });
  }
  function rend() { for (const f of faits.splice(0).reverse()) { f.b.n.forEach((n, j) => { n.nodeValue = f.o[j]; vus.delete(n) }); if (f.enf && f.enf.every(e => e.parentNode === f.b.b)) for (const e of f.enf) f.b.b.append(e) } blocs.forEach(b => b.n.forEach(n => vus.delete(n))); blocs.length = 0 }
  // Language of the page: what its words say, then what it declares
  const MOTS = { en: 'the and of to in is that for with you are this was have from not', fr: 'le la les des est une dans pour que qui sur avec pas vous nous sont', es: 'el los las una que por con para es del como más pero está son', de: 'der die das und ist nicht mit von ein eine für auf den sich dem', it: 'il di che è per una con sono non della del gli più anche', pt: 'o os uma não que com para é do da em são mais você por', nl: 'de het een en van is dat niet met voor op zijn aan', pl: 'i w na z nie się do jest że to jak dla', sv: 'och att det som är en på för med av inte', da: 'og det er en at på til af med ikke der som', cs: 'a je se na že to v s z do jako pro', ro: 'și de la în este cu pe nu care din pentru', tr: 've bir bu için ile da de çok olarak daha', fi: 'ja on ei että se hän oli mutta ovat kun', hu: 'a az és hogy nem egy is van meg de', id: 'dan yang di ini dengan untuk dari tidak pada itu' };
  function langue() {
    const s = (document.body.innerText || '').slice(0, 20000), dit = (document.documentElement.lang || '').toLowerCase().split(/[-_]/)[0], n = r => (s.match(r) || []).length, l = Math.max(1, n(/\p{L}/gu));
    for (const [c, r] of [['ja', /[\u3040-\u30ff]/g], ['ko', /[\uac00-\ud7af]/g], ['zh', /[\u4e00-\u9fff]/g], ['el', /[\u0370-\u03ff]/g], ['he', /[\u0590-\u05ff]/g], ['th', /[\u0e00-\u0e7f]/g], ['hi', /[\u0900-\u097f]/g]]) if (n(r) / l > (c === 'ja' ? .08 : .3)) return c;
    if (n(/[\u0600-\u06ff]/g) / l > .3) return dit === 'fa' || dit === 'ur' ? dit : /[پچژگ]/.test(s) ? 'fa' : 'ar'; if (n(/[\u0400-\u04ff]/g) / l > .3) return ['bg', 'uk', 'sr', 'be'].includes(dit) ? dit : /[іїєґ]/.test(s) ? 'uk' : 'ru';
    const m = s.toLowerCase().match(/\p{L}+/gu) || [], c = {}; for (const x of m) c[x] = (c[x] || 0) + 1; const v = Object.entries(MOTS).map(([k, w]) => [w.split(' ').reduce((t, x) => t + (c[x] || 0), 0) / Math.max(1, m.length), k]).sort((a, b) => b[0] - a[0]);
    return m.length > 15 && v[0][0] > .06 && v[0][0] > v[1][0] * 1.25 ? v[0][1] : dit;
  }
  return { ramasse, lit, pose, rend, langue, fait: () => faits.length };
})();
