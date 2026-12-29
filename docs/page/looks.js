// From Flix Desk itself: ui/desk/looks.js.
// The looks of the clock and of the date, and the reciters: for the desktop
// and for the panel, which shows each look as it really is.
(() => {
  const HM = '<span class="hm" dir="ltr"><b data-k="hh"></b><i class="colon">:</i><b data-k="mm"></b></span>';
  const PERIOD = '<small class="period" data-k="period"></small>';
  const STAR = '<svg class="star" viewBox="0 0 24 24"><path d="M12 3l2.2 3.6 4.1-1-1 4.1L21 12l-3.7 2.3 1 4.1-4.1-1L12 21l-2.2-3.6-4.1 1 1-4.1L3 12l3.7-2.3-1-4.1 4.1 1z"/></svg>';
  const spoke = (c, k, n, r1, r2, cls) => {
    const a = (k / n) * 2 * Math.PI, p = r => `${(c + r * Math.sin(a)).toFixed(2)}" y@="${(c - r * Math.cos(a)).toFixed(2)}`;
    return `<line class="${cls}" x1="${p(r1).replace('@', 1)}" x2="${p(r2).replace('@', 2)}"/>`;
  };
  const many = (n, f) => Array.from({ length: n }, (_, k) => f(k)).join('');

  const CLOCKS = {
    glass: `<div class="ck-glass fade" data-k="glass"></div>`,
    wave: `<div class="ck-glass fade" data-k="glass" data-wavy="1"></div>`,
    // In the order of src/art/mod.rs, which draws them: all of them need the wallpaper.
    ...Object.fromEntries(['land', 'horizon', 'fog', 'stars', 'beams', 'water', 'carved', 'mirror', 'drip', 'paper'].map(k => [k, `<div class="ck-glass fade" data-k="glass" data-art="${k}"></div>`])),
    minimal: `<div class="ck-minimal fade">${HM}</div>`,
    glow: `<div class="ck-glow fade"><div class="greet" data-k="greet"></div><div class="big" dir="ltr">${HM}${PERIOD}</div></div>`,
    ring: `<div class="ck-ring"><div class="disc glass"></div><svg class="fade" viewBox="0 0 236 236">${many(24, k => spoke(118, k, 24, k % 6 ? 108 : 106, 112, 'tick'))}
      <circle class="track" cx="118" cy="118" r="100"/><circle class="arc" data-k="arc" cx="118" cy="118" r="100" pathLength="1000" stroke-dasharray="0 1000"/><circle class="knob" data-k="knob" r="5" cx="118" cy="18"/></svg>
      <div class="in fade">${HM}${PERIOD}</div></div>`,
    card: `<div class="ck-card glass"><div class="fade">${HM}${PERIOD}</div></div>`,
    line: `<div class="ck-line fade" dir="ltr">${HM}${PERIOD}</div>`,
    analog: `<div class="ck-analog"><div class="disc glass"></div><svg class="fade" viewBox="0 0 240 240">${many(60, k => k % 5 ? spoke(120, k, 60, 108, 111, 'tick') : spoke(120, k, 60, k % 15 ? 101 : 95, 111, 'tick hour'))}
      <line class="hand h" data-k="hour" x1="120" y1="130" x2="120" y2="66"/><line class="hand m" data-k="minute" x1="120" y1="134" x2="120" y2="38"/><circle class="pin" cx="120" cy="120" r="5.500"/></svg></div>`,
    flip: `<div class="ck-flip" dir="ltr"><div class="leaf glass"><b class="fade" data-k="hh"></b></div><div class="leaf glass"><b class="fade" data-k="mm"></b></div></div>`,
    stack: `<div class="ck-stack fade" dir="ltr"><b data-k="hh"></b><b class="mm" data-k="mm"></b></div>`,
    neon: `<div class="ck-neon fade">${HM}</div>`,
    dots: `<div class="ck-dots fade" dir="ltr" data-k="dots"></div>`,
    arabic: `<div class="ck-arabic fade" dir="ltr"><b data-k="hhAr"></b><i class="colon">:</i><b data-k="mmAr"></b></div>`,
  };
  const DATES = {
    plain: '<div class="dt-plain fade"><span class="greg" data-k="greg"></span><i class="sep"></i><span class="hijri" data-k="hijri"></span></div>',
    pill: '<div class="dt-pill glass"><div class="fade"><span class="hijri" data-k="hijri"></span><i class="split"></i><span class="greg" data-k="greg"></span></div></div>',
    stack: '<div class="dt-stack fade"><span class="hijri" data-k="hijri"></span><span class="greg" data-k="greg"></span></div>',
    hero: `<div class="dt-hero fade"><span class="hijri" data-k="hijri"></span><div class="divider"><i></i>${STAR}<i></i></div><span class="greg" data-k="greg"></span></div>`,
    tile: '<div class="dt-tile glass"><div class="fade"><span class="wd" data-k="weekday"></span><b class="greg" data-k="day"></b><span class="greg" data-k="month"></span><b class="hijri" data-k="hday"></b><span class="hijri" data-k="hmonth"></span></div></div>',
  };

  /// Each piece as a sign of itself, for the cards of the panel.
  const lines = (...all) => all.map(([x, y, w, o]) => `<rect x="${x}" y="${y}" width="${w}" height="4" rx="2" opacity="${o}"/>`).join('');
  const SIGHTS = {
    clock: '<b data-k="hh"></b><i>:</i><b data-k="mm"></b>',
    date: '<div data-k="day"></div>',
    prayers: '<svg viewBox="0 0 100 48"><path class="arc" stroke-dasharray="1 5" d="M8 45a42 42 0 0 1 84 0"/><path d="M50 12c1 4 15 10 15 20 0 2-.6 3.500-1.500 5H36.500c-.900-1.500-1.500-3-1.500-5 0-10 14-16 15-20zM34 39h32v7H55v-1a5 5 0 0 0-10 0v1H34z"/><circle class="lit" cx="83" cy="19" r="5"/></svg>',
    reminders: '<svg viewBox="0 0 100 48"><path class="lit" d="M66 31.500A20 20 0 1 1 48.500 4a16 16 0 0 0 17.500 27.500z"/><path d="M70 6c.7 4.300 1.700 5.300 6 6-4.300.7-5.300 1.700-6 6-.7-4.300-1.700-5.300-6-6 4.300-.7 5.300-1.700 6-6z"/><path opacity=".6" d="M84 22c.5 2.900 1.100 3.500 4 4-2.900.5-3.500 1.100-4 4-.5-2.900-1.100-3.500-4-4 2.900-.5 3.500-1.100 4-4z"/></svg>',
    verse: `<b>\ufd3e</b><svg viewBox="0 0 52 28">${lines([0, 6, 52, .9], [8, 18, 36, .5])}</svg><b>\ufd3f</b>`,
    hadith: `<svg viewBox="0 0 100 48"><path class="lit" d="M88 8v8c0 4-2 6.500-6 7.500v-3.500c1.800-.6 2.600-1.700 2.700-3.500H81V8zM78 8v8c0 4-2 6.500-6 7.500v-3.500c1.800-.6 2.600-1.700 2.700-3.500H71V8z"/>${lines([14, 13, 48, .9], [14, 25, 74, .55], [36, 37, 52, .55])}</svg>`,
  };

  // ---- the time in dots, five wide and seven high; one number is one line
  const DOTS = ['EHJLPHE', '4C4444E', 'EH1248V', 'V2421HE', '26AIV22', 'VGU11HE', '68GUHHE', 'V124888', 'EHHEHHE', 'EHHF12C'];
  const glyph = (rows, w) => `<svg viewBox="0 0 ${w * 10} 70" style="width:${w * 10}px">` + rows.map((r, y) => many(w, x => `<circle class="${r >> (w - 1 - x) & 1 ? 'lit' : ''}" cx="${x * 10 + 5}" cy="${y * 10 + 5}" r="3.700"/>`)).join('') + '</svg>';
  const dots = text => [...text].map(c => c === ':' ? glyph([0, 0, 1, 0, 1, 0, 0], 1) : glyph([...DOTS[+c]].map(d => parseInt(d, 32)), 5)).join('');

  /// The picture of a clock that the program draws. o.arts(time) gives the addresses of all.
  async function sample(el, time, o) {
    const mine = el.dataset.of = time + o.arts.of, all = await o.arts(time);
    if (el.dataset.of !== mine) return;
    const url = all?.[Object.keys(CLOCKS).filter(k => CLOCKS[k].includes('data-art')).indexOf(el.dataset.art)];
    if (!url) return DeskGlass.sample(el, time, [255, 255, 255]);
    const img = new Image(); img.alt = ''; img.src = url; el.replaceChildren(img);
  }

  /// Fills a clock or a date in with a moment. o: { en, hour24, t }
  function paint(root, now, o) {
    const each = (k, f) => root.querySelectorAll(`[data-k="${k}"]`).forEach(f), put = (k, v) => each(k, el => el.textContent !== v && (el.textContent = v));
    const h = now.getHours(), m = now.getMinutes(), two = n => String(n).padStart(2, '0');
    const hh = two(o.hour24 ? h : h % 12 || 12), arabic = s => s.replace(/\d/g, d => '٠١٢٣٤٥٦٧٨٩'[d]);
    put('hh', hh); put('mm', two(m)); put('hhAr', arabic(hh)); put('mmAr', arabic(two(m)));
    put('period', o.hour24 ? '' : o.t(h < 12 ? 'am' : 'pm'));
    put('greet', o.t(h >= 4 && h < 12 ? 'morning' : h >= 12 && h < 17 && o.en ? 'afternoon' : 'evening'));
    // On the desktop the glass is cut from the wallpaper (glassClock() in desk.js).
    each('glass', el => o.wall ? el.dataset.time = hh + ':' + two(m) : el.dataset.art && o.arts ? sample(el, hh + ':' + two(m), o) : DeskGlass.sample(el, hh + ':' + two(m), o.ink ?? [255, 255, 255], el.dataset.wavy));
    each('dots', el => el.dataset.of !== hh + m && (el.innerHTML = dots(hh + ':' + two(m)), el.dataset.of = hh + m));
    const turn = (k, deg, c) => each(k, el => el.setAttribute('transform', `rotate(${deg} ${c} ${c})`));
    turn('hour', (h % 12) * 30 + m / 2, 120); turn('minute', m * 6, 120);
    // the ring: how much of the day has passed
    const day = (h * 60 + m) / 1440, a = day * 2 * Math.PI;
    each('arc', el => el.setAttribute('stroke-dasharray', `${(day * 1000).toFixed(1)} 1000`));
    each('knob', el => { el.setAttribute('cx', (118 + 100 * Math.sin(a)).toFixed(2)); el.setAttribute('cy', (118 - 100 * Math.cos(a)).toFixed(2)); });
    const greg = f => new Intl.DateTimeFormat(o.en ? 'en-GB' : 'ar-u-nu-latn', f).format(now);
    const hijri = f => new Intl.DateTimeFormat(o.en ? 'en-u-ca-islamic-umalqura' : 'ar-SA-u-ca-islamic-umalqura-nu-latn', f).format(now);
    put('greg', greg({ weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }));
    put('hijri', hijri({ day: 'numeric', month: 'long', year: 'numeric' }));
    put('weekday', greg({ weekday: 'long' })); put('day', String(now.getDate())); put('month', greg({ month: 'long', year: 'numeric' }));
    put('hday', hijri({ day: 'numeric' })); put('hmonth', hijri({ month: 'long', year: 'numeric' }));
  }

  globalThis.DeskLooks = { CLOCKS, paint };
})();
