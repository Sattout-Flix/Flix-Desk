// Draws the page from window.APP. The clocks are Flix Desk's own (glass.js and looks.js), and so are the eyes.
(function () {
  "use strict";
  // The folder of the site, from /en/ as well.
  var ROOT = document.currentScript.src.replace(/page\/page\.js.*$/, "");
  var A = window.APP, root = document.documentElement, app = document.getElementById("app");
  var repo = "https://github.com/" + A.repo, download = repo + "/releases/latest/download/" + A.setup;
  // The program's six, with their squares.
  var colors = [["orange", "#ffa24a, #e8540c", ["برتقالي", "Orange"]], ["blue", "#7dd3fc, #2563eb", ["أزرق", "Blue"]], ["yellow", "#fde68a, #f59e0b", ["أصفر", "Yellow"]], ["green", "#86efac, #16a34a", ["أخضر", "Green"]], ["purple", "#d8b4fe, #7c3aed", ["بنفسجي", "Purple"]], ["red", "#ff8a92, #c8152c", ["أحمر", "Red"]]];
  // /en/ is English for everyone: that link was sent on purpose.
  var lang = location.href.indexOf(ROOT + "en/") === 0 ? "en" : stored("lang") || ((navigator.language || "").indexOf("ar") === 0 ? "ar" : "en");
  var theme = stored("theme") || "dark", accent = stored("accent-" + A.name);
  if ((accent || "").toUpperCase() === A.accent) accent = "orange";
  if (!own(accent) && !colors.some(function (c) { return c[0] === accent; })) accent = "orange";
  var look = "glass", eyes = "shiny", version = A.version, picked = { pet: 0, tour: 0 }, off = {};
  var still = matchMedia("(prefers-reduced-motion: reduce)"), hovers = matchMedia("(hover: hover)");
  var $ = function (s) { return app.querySelector(s); };

  function stored(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }
  function keep(k, v) { try { localStorage.setItem(k, v); } catch (e) { } }
  function w(pair) { return pair[lang === "ar" ? 0 : 1]; }
  function esc(s) { return String(s).replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); }
  function t(pair) { return esc(w(pair)); }
  function pic(path) { return path.replace("{lang}", lang); }

  // ---- colors, by the program's own accent.js
  function own(c) { return /^#[\da-f]{6}$/i.test(c || ""); }
  function paint() { accentOn(root, accent); }
  function swatches() {
    return '<div class="swatches" role="group" aria-label="' + t(["لون الصفحة", "Page color"]) + '">' + colors.map(function (c) {
      return '<button class="swatch" data-color="' + c[0] + '" style="--c:linear-gradient(150deg, ' + c[1] + ')" aria-pressed="' + (c[0] === accent) + '" aria-label="' + t(c[2]) + '"></button>';
    }).join("") + '<label class="swatch any' + (own(accent) ? " on" : "") + '" title="' + t(["لون من اختيارك", "A color of your own"]) + '"><input type="color" id="own" aria-label="' + t(["لون من اختيارك", "A color of your own"]) + '" value="' + (own(accent) ? accent : A.accent) + '"></label></div>';
  }
  function choose(c) {
    accent = c; keep("accent-" + A.name, c); paint();
    app.querySelectorAll(".swatch[data-color]").forEach(function (b) { b.setAttribute("aria-pressed", b.dataset.color === c); });
    $(".swatch.any").classList.toggle("on", own(c)); scene();
  }

  // ---- the page
  function section(id, title, body) { return '<section id="' + id + '"><h2>' + title + "</h2>" + body + "</section>"; }
  function shot(name, alt) {
    var S = window.SHOTS[lang], phone = name + "-m", at = ROOT + "page/shots/" + lang + "/", s = S[name], m = S[phone];
    return '<picture>' + (m ? '<source media="(max-width: 760px)" srcset="' + at + phone + '.webp" width="' + m[0] + '" height="' + m[1] + '">' : "") + '<img loading="lazy" src="' + at + name + '.webp" width="' + s[0] + '" height="' + s[1] + '" alt="' + t(alt) + '"></picture>';
  }
  function tour(key, T) {
    var on = T.items[picked[key]];
    return '<div class="tour" data-tour="' + key + '"><div class="tabs" role="tablist" aria-label="' + t(T.title) + '">' + T.items.map(function (it, i) {
      var is = i === picked[key];
      return '<button class="pill" role="tab" id="' + key + i + '" data-tab="' + i + '" aria-selected="' + is + '" aria-controls="' + key + '-panel" tabindex="' + (is ? 0 : -1) + '">' + t(it[0]) + "</button>";
    }).join("") + '</div><figure id="' + key + '-panel" role="tabpanel" aria-labelledby="' + key + picked[key] + '"><figcaption>' + t(on[1]) + '</figcaption><div class="full">' + shot(on[2], on[0]) + "</div></figure></div>";
  }
  function pick(key, i) {
    var T = key === "pet" ? A.pet : A.tour, it = T.items[i], box = $('[data-tour="' + key + '"]');
    picked[key] = i;
    box.querySelectorAll("[role=tab]").forEach(function (b, n) { b.setAttribute("aria-selected", n === i); b.tabIndex = n === i ? 0 : -1; });
    box.querySelector("figure").setAttribute("aria-labelledby", key + i);
    box.querySelector("figcaption").textContent = w(it[1]);
    box.querySelector(".full").innerHTML = shot(it[2], it[0]);
  }
  function yours() {
    var Y = A.yours, words = function (x) { return "<h3>" + t(x[0]) + "</h3><p>" + t(x[1]) + "</p>"; };
    return '<div class="yours"><div class="wide"><div class="show sky">' + shot("prayers", Y.pray[0]) + "</div>" + words(Y.pray) + '</div><div><div class="show list">' +
      Y.parts[2].map(function (p) { return '<button role="switch" data-part="' + p[0] + '" aria-checked="' + !off[p[0]] + '"><span>' + t(p[1]) + "</span><i></i></button>"; }).join("") + "</div>" + words(Y.parts) +
      '</div><div><div class="show"><img src="' + ROOT + 'page/mishmish-asleep.webp" alt="" loading="lazy" class="sleeps"></div>' + words(Y.quiet) + '</div><div class="wide"><div class="show"><div class="menu" aria-hidden="true"><span>' + t(Y.back[3]) + "</span><span>" + t(Y.back[2]) + "</span></div></div>" + words(Y.back) + "</div></div>";
  }
  function pills(list, on, name) {
    return list.map(function (c) { return '<button class="pill" data-' + name + '="' + c[0] + '" aria-pressed="' + (c[0] === on) + '">' + t(c[1]) + "</button>"; }).join("");
  }

  function draw() {
    var ar = lang === "ar";
    // So the address that is copied or sent has the picture and the words of this language.
    var here = ROOT + (lang === "en" ? "en/" : "");
    if (location.href.split("#")[0] !== here) history.replaceState(null, "", here + location.hash);
    root.lang = lang; root.dir = ar ? "rtl" : "ltr"; root.dataset.theme = theme;
    document.title = A.name + " · " + w(["غيّر شكل ويندوز 11 مجانًا", "Customize Windows 11, free"]);
    paint();
    app.innerHTML =
      '<div class="notchi"><button id="notchi" data-eyes="' + eyes + '" aria-expanded="false" aria-controls="notchi-in" aria-label="' + t(["نوتشي: افتحه", "Notchi: open it"]) + '"><span class="eyes"><i></i><i></i></span></button>' +
        '<div id="notchi-in" hidden><p class="n-time"><b dir="ltr"></b><span></span></p><p class="n-said">' + t(A.notchi.said) + '</p><p class="n-head">' + t(A.notchi.eyes) + '</p><div class="kinds">' +
        A.notchi.kinds.map(function (k) { return '<button data-kind="' + k[0] + '" data-eyes="' + k[0] + '" aria-pressed="' + (k[0] === eyes) + '" aria-label="' + t(k[1]) + '" title="' + t(k[1]) + '"><span class="eyes"><i></i><i></i></span></button>'; }).join("") + "</div></div></div>" +
      '<div class="land" aria-hidden="true"><canvas id="land"></canvas></div>' +
      '<header><a class="brand" href="#top"><img src="' + ROOT + 'page/icon.png" alt=""><span>' + esc(A.name) + "</span></a>" +
        '<nav><a href="#tour">' + t(["الجولة", "Tour"]) + '</a><a href="#pet">' + t(["مشمش", "Mishmish"]) + '</a><a href="#faq">' + t(A.faq.title) + '</a><a href="' + repo + '">GitHub</a></nav>' +
        '<button class="small" id="theme" aria-label="' + t(["غامق أو فاتح", "Dark or light"]) + '">' + (theme === "dark" ? "☀" : "☾") + "</button>" +
        '<button class="small" id="lang" lang="' + (ar ? "en" : "ar") + '">' + (ar ? "English" : "العربية") + "</button></header>" +
      '<main id="top"><div class="hero">' +
          "<h1>" + esc(A.name) + '</h1><p class="eyebrow">' + t(A.tagline) + '</p><p class="intro">' + t(A.intro) + "</p>" +
          '<p class="actions"><button class="btn main copy" id="copy">' + t(["أرسل الرابط إلى كمبيوترك", "Send the link to your PC"]) + '</button><a class="btn main get" href="' + download + '">' + t(["نزّل مجانًا", "Download free"]) + '</a><button class="btn try-notchi" id="try-notchi">' + t(["جرّب نوتشي", "Try Notchi"]) + "</button></p>" +
          '<p class="meta">' + t(A.needs) + "</p>" +
          '<div class="stage"><div class="clock looks" dir="ltr" role="img"></div><div class="walker" aria-hidden="true"><i></i></div></div>' +
          '<div class="try"><p>' + t(A.clocksSaid) + '</p><div class="row" role="group" aria-label="' + t(["شكل الساعة", "Look of the clock"]) + '">' + pills(A.clocks, look, "look") + "</div>" + swatches() + "</div></div>" +
        section("tour", t(A.tour.title), tour("tour", A.tour)) +
        section("yours", t(A.yours.title), yours()) +
        section("pet", t(A.pet.title), '<p class="lead">' + t(A.pet.lead) + "</p>" + tour("pet", A.pet) + '<div class="clips">' + A.clips.map(function (c) {
          return '<div><img class="clip" src="' + ROOT + 'page/mishmish-' + c[0] + '-still.webp" data-clip="' + ROOT + 'page/mishmish-' + c[0] + '.webp" width="' + c[1] + '" height="' + c[2] + '" alt="" loading="lazy"><h3>' + t(c[3]) + "</h3><p>" + t(c[4]) + "</p></div>";
        }).join("") + "</div>") +
        section("facts", t(A.factsTitle), '<ul class="facts">' + A.facts.map(function (f) {
          return '<li><p class="count"><b>' + esc(f[0]) + "</b> <span>" + t(f[1]) + "</span></p><p>" + t(f[2]) + "</p>" +
            (f[3].length ? '<ul class="chips">' + f[3].map(function (c) { return '<li style="--c:' + c[1] + '" dir="auto">' + t(c[0]) + "</li>"; }).join("") + "</ul>" : "") + "</li>";
        }).join("") + "</ul>") +
        section("flow", t(A.flow.title), '<ol class="flow">' + A.flow.steps.map(function (s) { return "<li><h3>" + t(s[0]) + "</h3><p>" + t(s[1]) + "</p></li>"; }).join("") + "</ol>") +
        section("faq", t(A.faq.title), A.faq.items.map(function (q) { return "<details><summary>" + t(q[0]) + "</summary><p>" + t(q[1]) + "</p></details>"; }).join("")) +
        '<div class="last"><img src="' + ROOT + 'page/mishmish-asleep.webp" alt="" loading="lazy"><p>' + t(A.end) + '</p><p class="said">' + t(A.endSaid) + '</p><a class="btn main" href="' + download + '">' + t(["نزّل", "Download"]) + " " + esc(A.name) + '</a><p class="meta">' + t(["النسخة", "Version"]) + ' <b id="version">' + esc(version) + "</b></p></div>" +
      "</main>" +
      '<footer><span class="flix"><img src="' + ROOT + 'page/flix.png" alt=""> FLIX</span><a href="' + repo + '">' + t(["الكود على GitHub", "Source on GitHub"]) + '</a><a href="' + repo + '/issues">' + t(["مشكلة أو فكرة؟", "A problem or an idea?"]) + '</a><a href="' + repo + '/blob/main/LICENSE">GPL-3.0</a></footer>';
    apply(); clips(); scene(); tick();
  }

  // ---- the three switches, and the clips that play only while they are seen
  function apply() { $(".notchi").hidden = !!off.notchi; $(".walker").hidden = !!off.pet; $(".clock").style.visibility = off.clock ? "hidden" : ""; }
  var watch = window.IntersectionObserver && new IntersectionObserver(function (list) {
    list.forEach(function (e) { var i = e.target; if (e.isIntersecting && !still.matches) { if (!i.dataset.still) i.dataset.still = i.getAttribute("src"); i.src = i.dataset.clip; } else if (i.dataset.still) i.src = i.dataset.still; });
  }, { threshold: .35 });
  function clips() { if (watch) { watch.disconnect(); app.querySelectorAll(".clip").forEach(function (i) { watch.observe(i); }); } }

  // ---- the land: the sky, and three hills with the clock behind the first
  var hill = [], size = {};
  // The sky takes the color that was chosen, as the program's own first page does.
  function shades() {
    var css = getComputedStyle(root), get = function (k) { return css.getPropertyValue(k).match(/[\d.]+/g).slice(0, 3).map(Number); };
    var hex = function (k) { var v = css.getPropertyValue(k).trim(); return v[0] === "#" ? [1, 3, 5].map(function (i) { return parseInt(v.slice(i, i + 2), 16); }) : get(k); };
    var mix = function (a, b, by) { return "rgb(" + a.map(function (v, i) { return Math.round(v * (1 - by) + b[i] * by); }).join(",") + ")"; };
    var s1 = get("--sky"), s2 = get("--sky-2"), a = get("--a"), high = hex("--high"), W = [255, 255, 255], N = [20, 15, 46];
    if (theme === "dark") return { sky: [[0, mix(N, N, 0)], [.42, mix(s2, N, .15)], [.72, mix(s1, s1, 0)], [.92, mix(s1, high, .62)], [1, mix(high, W, .08)]], hills: [mix(s2, s1, .3), mix(s2, N, .55)] };
    return { sky: [[0, mix(s2, W, .78)], [.45, mix(s1, W, .78)], [.75, mix(a, W, .68)], [1, mix(high, W, .45)]], hills: [mix(s1, W, .5), mix(s1, W, .72)] };
  }
  function scene() {
    var hero = $(".hero"), stage = $(".stage"), c = $("#land"), W = root.clientWidth, d = Math.min(devicePixelRatio || 1, 2);
    var top = stage.getBoundingClientRect().top - app.getBoundingClientRect().top, tall = stage.offsetHeight, H = Math.round(hero.getBoundingClientRect().bottom - app.getBoundingClientRect().top + 60);
    var small = Math.min(1, W / 1200), dark = theme === "dark";
    // How far down each hill begins at x, in the page's pixels.
    hill = [
      function (x) { return top + tall * .80 - 26 * small * Math.sin(x / (190 * small + 40) + .6) - 8 * small * Math.sin(x / 61 + 1); },
      function (x) { return top + tall * .93 - 18 * small * Math.sin(x / (240 * small + 50) + 2.6) - 5 * small * Math.sin(x / 83); },
      function (x) { return top + tall + 22 - 14 * small * Math.sin(x / (310 * small + 60) + 4.4); }
    ];
    c.width = W * d; c.height = H * d; c.style.height = H + "px";
    var p = c.getContext("2d"), sky = p.createLinearGradient(0, 0, 0, top + tall); p.scale(d, d);
    var S = shades();
    S.sky.forEach(function (s) { sky.addColorStop(s[0], s[1]); });
    p.fillStyle = sky; p.fillRect(0, 0, W, H);
    if (dark) for (var i = 0; i < 110; i++) { p.fillStyle = "rgba(255,255,255," + (.2 + (i % 5) / 9) + ")"; p.beginPath(); p.arc(i * 61.803 % 100 / 100 * W, i * 37.31 % 100 / 100 * top * 1.05, i % 7 ? .8 : 1.4, 0, 7); p.fill(); }
    var base = getComputedStyle(root).getPropertyValue("--bg").trim();
    hill.forEach(function (y, n) {
      p.fillStyle = n === 2 ? base : S.hills[n];
      p.beginPath(); p.moveTo(0, H); for (var x = 0; x <= W; x += 3) p.lineTo(x, y(x)); p.lineTo(W, y(W)); p.lineTo(W, H); p.fill();
    });
    size = { W: W, H: H, top: top, tall: tall, dpr: d };
    clock(true); place();
  }

  // ---- the clock, as the program draws it
  function two(n) { return String(n).padStart(2, "0"); }
  function clock(anew) {
    var el = $(".clock"), now = new Date(), text = two(now.getHours()) + ":" + two(now.getMinutes()), G = window.DeskGlass;
    if (!anew && el.dataset.at === text) return;
    el.dataset.at = text; el.setAttribute("aria-label", w(["الساعة", "Clock"]) + " " + text);
    if (look === "glass" || look === "wave") {
      var land = $("#land"), unit = Math.min(size.tall / 3.05, (size.W - 36) / (G.row("00:00").width + .3)), left = size.W / 2 - G.row(text).width * unit / 2, top = size.top + 6;
      var x0 = size.W / 2 - unit * 3.2, line = Float32Array.from({ length: Math.ceil(unit * 6.4) }, function (_, i) { return hill[0](x0 + i) - top; });
      var pad = Math.ceil(unit * .2), wall = { image: land, x: 0, y: 0, w: size.W, h: size.H }, canvas = document.createElement("canvas");
      var ink = theme === "dark" ? [255, 255, 255] : [96, 40, 96];
      var fits = (look === "wave" ? G.drape : G.fit)(text, unit, left, size.tall + 20, { line: line, k: 1, x: x0 });
      if (look === "glass") fits.h += unit * .7;   // the feet go well down behind the hill
      G.draw(canvas, { wall: wall, text: text, unit: unit, left: left, top: top, dpr: size.dpr, ink: ink }, fits, pad);
      canvas.style.cssText = "position:absolute;width:" + canvas.width / size.dpr + "px;left:" + (left - pad - el.getBoundingClientRect().left) + "px;top:" + (6 - pad) + "px";
      el.className = "clock looks"; el.replaceChildren(canvas);
    } else {
      el.className = "clock looks plain"; el.innerHTML = "<div>" + DeskLooks.CLOCKS[look] + "</div>";
      DeskLooks.paint(el, now, { en: lang === "en", hour24: true, t: function () { return ""; } });
      var box = el.firstChild, by = Math.min(size.tall * .74 / box.offsetHeight, (size.W - 40) / box.offsetWidth, 1.25);
      box.style.transform = "scale(" + by + ")"; box.style.marginTop = (size.tall * .78 - box.offsetHeight * by) / 2 + "px";
    }
  }

  // ---- Mishmish walks on the front hill, and sits down now and then
  var walk = { x: .12, to: .3, until: 0, step: 0, was: 0, sits: true }, seen = true;
  function place() {
    var el = $(".walker"); if (!el || !hill.length) return;
    var x = walk.x * size.W; el.className = "walker" + (walk.sits ? " sits" : "") + (walk.to < walk.x ? " back" : "");
    el.style.transform = "translate(" + (x - el.parentNode.getBoundingClientRect().left) + "px," + (hill[2](x) - size.top) + "px)";
    if (!walk.sits) el.firstChild.style.setProperty("--n", Math.floor(walk.step) % 12); else el.firstChild.style.setProperty("--n", 0);
  }
  function go(now) {
    var dt = Math.min(.1, (now - walk.was) / 1000); walk.was = now;
    if (walk.sits) return void (now > walk.until && (walk.sits = false, walk.to = .08 + Math.random() * .84));
    var by = 34 * dt / size.W, left = walk.to - walk.x;
    if (Math.abs(left) <= by) { walk.sits = true; walk.until = now + 4000 + Math.random() * 5000; } else { walk.x += Math.sign(left) * by; walk.step += dt * 11; }
    place();
  }
  setInterval(function () { if (size.W && seen && !document.hidden && !still.matches) go(performance.now()); }, 50);

  // ---- Notchi
  var openAt = 0, closeAt = 0, pinned = false, gaze = { x: 0, y: 0 }, waits = false;
  function open(on, back) {
    var b = $("#notchi"), box = $(".notchi"); clearTimeout(openAt); clearTimeout(closeAt); if (!on) pinned = false;
    if ((b.getAttribute("aria-expanded") === "true") === on) return;
    b.setAttribute("aria-expanded", on); box.classList.toggle("open", on); $("#notchi-in").hidden = !on;
    b.setAttribute("aria-label", w(on ? ["نوتشي: أغلقه", "Notchi: close it"] : ["نوتشي: افتحه", "Notchi: open it"]));
    if (on) { openedAt = scrollY; time(); } else if (back) b.focus();
  }
  function time() {
    var now = new Date(), day = { weekday: "long", day: "numeric", month: "long" }, ar = lang === "ar";
    $(".n-time b").textContent = two(now.getHours()) + ":" + two(now.getMinutes());
    $(".n-time span").innerHTML = esc(now.toLocaleDateString(ar ? "ar-u-nu-latn" : "en-GB", day)) + "<br>" + esc(new Intl.DateTimeFormat(ar ? "ar-SA-u-ca-islamic-umalqura-nu-latn" : "en-u-ca-islamic-umalqura", { day: "numeric", month: "long", year: "numeric" }).format(now));
  }
  function stare(e) {
    gaze.x = e.clientX; gaze.y = e.clientY; if (waits || still.matches) return; waits = true;
    requestAnimationFrame(function () {
      waits = false; var box = $(".notchi"), r = box.getBoundingClientRect(), dx = gaze.x - r.left - r.width / 2, dy = gaze.y - 18, far = Math.max(1, Math.hypot(dx, dy));
      var k = Math.min(1, far / 160); box.style.setProperty("--gx", (dx / far * k).toFixed(2)); box.style.setProperty("--gy", (dy / far * k).toFixed(2));
    });
  }
  addEventListener("pointermove", stare, { passive: true }); addEventListener("pointerdown", stare, { passive: true });
  (function blink() { setTimeout(function () { if (!document.hidden && !still.matches) { var b = $(".notchi"); b.classList.add("blink"); setTimeout(function () { $(".notchi").classList.remove("blink"); }, 130); } blink(); }, 4000 + Math.random() * 3000); })();
  app.addEventListener("pointerover", function (e) { if (e.pointerType === "mouse" && hovers.matches && e.target.closest(".notchi")) { clearTimeout(closeAt); clearTimeout(openAt); openAt = setTimeout(open, 120, true); } });
  app.addEventListener("pointerout", function (e) { if (e.pointerType === "mouse" && e.target.closest(".notchi") && !(e.relatedTarget && e.relatedTarget.closest && e.relatedTarget.closest(".notchi"))) { clearTimeout(openAt); if (!pinned) closeAt = setTimeout(open, 300, false); } });
  document.addEventListener("pointerdown", function (e) { if (!e.target.closest(".notchi")) open(false); });

  function flip(part) { off[part] = !off[part]; var b = $('[data-part="' + part + '"]'); b.setAttribute("aria-checked", !off[part]); apply(); }

  // ---- what is pressed
  app.addEventListener("click", function (e) {
    var b = e.target.closest("button"); if (!b) return;
    if (b.id === "lang" || b.id === "theme") {
      if (b.id === "lang") { lang = lang === "ar" ? "en" : "ar"; keep("lang", lang); } else { theme = theme === "dark" ? "light" : "dark"; keep("theme", theme); }
      var y = scrollY, id = b.id; draw(); scrollTo({ top: y, behavior: "instant" }); document.getElementById(id).focus({ preventScroll: true });
    }
    else if (b.id === "notchi") { var is = b.getAttribute("aria-expanded") === "true"; if (is && !pinned && hovers.matches) pinned = true; else { open(!is); pinned = !is; } }
    else if (b.id === "try-notchi") { e.preventDefault(); if (off.notchi) flip("notchi"); open(true); pinned = true; $("#notchi").focus({ preventScroll: true }); }
    else if (b.dataset.part) flip(b.dataset.part);
    else if (b.id === "copy") {
      var link = location.href.split("#")[0];
      if (navigator.share) navigator.share({ title: A.name, url: link }).catch(function () { });
      else navigator.clipboard.writeText(link).then(function () { b.textContent = w(["نُسخ الرابط", "Link copied"]); }, function () { });
    }
    else if (b.dataset.color) choose(b.dataset.color);
    else if (b.dataset.look) { look = b.dataset.look; app.querySelectorAll("[data-look]").forEach(function (x) { x.setAttribute("aria-pressed", x === b); }); clock(true); }
    else if (b.dataset.kind) { eyes = b.dataset.kind; $("#notchi").dataset.eyes = eyes; app.querySelectorAll("[data-kind]").forEach(function (x) { x.setAttribute("aria-pressed", x === b); }); }
    else if (b.dataset.tab) pick(b.closest("[data-tour]").dataset.tour, +b.dataset.tab);
  });
  app.addEventListener("keydown", function (e) {
    var b = e.target.closest("[role=tab]"); if (!b) return;
    var key = b.closest("[data-tour]").dataset.tour, n = (key === "pet" ? A.pet : A.tour).items.length, i = picked[key], on = root.dir === "rtl" ? "ArrowLeft" : "ArrowRight", back = root.dir === "rtl" ? "ArrowRight" : "ArrowLeft";
    if (e.key === "ArrowDown" || e.key === on) i = (i + 1) % n; else if (e.key === "ArrowUp" || e.key === back) i = (i + n - 1) % n; else if (e.key === "Home") i = 0; else if (e.key === "End") i = n - 1; else return;
    e.preventDefault(); pick(key, i); document.getElementById(key + i).focus();
  });
  addEventListener("keydown", function (e) { if (e.key === "Escape" && $(".notchi.open")) open(false, true); });
  app.addEventListener("input", function (e) { if (e.target.id === "own") choose(e.target.value); });

  function tick() { clock(false); if ($(".notchi.open")) time(); }
  setInterval(function () { if (!document.hidden) tick(); }, 1000);
  document.addEventListener("visibilitychange", function () { if (!document.hidden) tick(); });
  draw();
  var wide = root.clientWidth, later = 0;
  addEventListener("resize", function () { if (root.clientWidth === wide) return; wide = root.clientWidth; clearTimeout(later); later = setTimeout(scene, 120); });
  var openedAt = 0;
  addEventListener("scroll", function () { seen = scrollY < size.H; if ($(".notchi.open") && Math.abs(scrollY - openedAt) > 120) open(false); }, { passive: true });
  if (document.fonts) document.fonts.ready.then(scene);

  fetch("https://api.github.com/repos/" + A.repo + "/releases/latest").then(function (r) { return r.ok ? r.json() : null; }).then(function (j) {
    if (j && j.tag_name) { version = j.tag_name.replace(/^v/, ""); $("#version").textContent = version; }
  }).catch(function () { });
})();
