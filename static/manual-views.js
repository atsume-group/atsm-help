/* =====================================================
 * Manual Views — 28 steps × 3 layouts × multi-photo
 * Atsume THE HELP / Kitting OS
 *
 * Adapted from the design prototype: the three view renderers are unchanged
 * (they produce the design's exact markup), but PHASES/STEPS now come from the
 * backend-injected `#manual-data` JSON instead of being hard-coded — so the UI
 * is the design, the content is the live service.
 * ===================================================== */

(function () {
  "use strict";

  // ── data: injected by the server as <script type="application/json"> ──
  var dataEl = document.getElementById("manual-data");
  if (!dataEl) return;
  var DATA;
  try {
    DATA = JSON.parse(dataEl.textContent);
  } catch (e) {
    return;
  }
  var PHASES = DATA.phases || [];
  var STEPS = DATA.steps || [];
  if (!STEPS.length) return;

  // ── small helpers ──
  function esc(s) {
    return String(s == null ? "" : s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }
  function pad2(n) {
    return String(n).padStart(2, "0");
  }

  // img kind: hero / detail / after / before / ok / dont
  var KIND_META = {
    hero: { label: "HERO", cls: "k-hero" },
    detail: { label: "DETAIL", cls: "k-detail" },
    after: { label: "AFTER", cls: "k-after" },
    before: { label: "BEFORE", cls: "k-before" },
    ok: { label: "OK", cls: "k-ok" },
    dont: { label: "DON'T", cls: "k-dont" },
  };

  // One photo: a real <img> once shot, a captioned placeholder until then.
  function imgph(img) {
    var meta = KIND_META[img.k] || KIND_META.detail;
    if (img.src) {
      return (
        '<div class="imgph2 ' + meta.cls + ' has-img">' +
        '<img src="' + esc(img.src) + '" alt="' + esc(img.l) + '" loading="lazy">' +
        '<span class="imgph2-tag">' + meta.label + "</span>" +
        "</div>"
      );
    }
    return (
      '<div class="imgph2 ' + meta.cls + '">' +
      '<span class="imgph2-tag">' + meta.label + "</span>" +
      '<span class="imgph2-label">' + esc(img.l) + "</span>" +
      "</div>"
    );
  }

  function phaseOf(s) {
    return PHASES[s.ph - 1] || { n: s.ph, name: "", en: "", count: 0, time: "" };
  }

  // ─────────────────────────────────────
  // VIEW A: Step-by-step（新人向け：1工程 / 大きく / 複数写真）
  // ─────────────────────────────────────
  function renderStepByStep(idx) {
    var c = document.getElementById("view-step");
    var s = STEPS[idx];
    var ph = phaseOf(s);
    var hero = s.imgs[0];
    var rest = s.imgs.slice(1);

    c.innerHTML =
      '<div class="sbs-stage">' +
      '<div class="sbs-hdr">' +
      '<span class="kicker" style="margin:0"><span class="dot dot-a"></span>PHASE ' +
      ph.n + " / 4 · " + esc(ph.name) + " — " + esc(ph.en) + "</span>" +
      '<span class="mono" style="font-size:12px;color:var(--mute);letter-spacing:.12em">STEP ' +
      pad2(s.n) + " / " + STEPS.length + " · 写真 " + s.imgs.length + "枚</span>" +
      "</div>" +
      '<div class="sbs-body">' +
      '<div class="sbs-gallery">' +
      '<div class="sbs-hero">' + (hero ? imgph(hero) : "") + "</div>" +
      (rest.length
        ? '<div class="sbs-thumbs">' + rest.map(imgph).join("") + "</div>"
        : "") +
      "</div>" +
      '<div class="sbs-text">' +
      '<h3 class="sub-h" style="font-size:30px;line-height:1.22;margin-bottom:18px">' +
      esc(s.t) + "</h3>" +
      '<p class="body" style="font-size:16.5px;line-height:1.85;max-width:44ch">' +
      esc(s.d) + "</p>" +
      '<div class="sbs-req">' +
      '<p class="eyebrow" style="margin-bottom:4px;color:var(--accent)">REQUIREMENT</p>' +
      '<p class="mono" style="font-size:13px;font-weight:700">' + esc(s.note) + "</p>" +
      "</div></div></div>" +
      '<div class="sbs-nav">' +
      '<button class="btn btn-lg" id="sbs-prev" ' + (idx === 0 ? "disabled" : "") + ">← 前のステップ</button>" +
      '<div class="sbs-progress">' +
      '<div class="sbs-dots">' +
      STEPS.map(function (_, i) {
        return (
          '<span class="sbs-dot ' + (i === idx ? "on" : "") + " " +
          (i < idx ? "done" : "") + '" data-jump="' + i +
          '" title="STEP ' + (i + 1) + '"></span>'
        );
      }).join("") +
      "</div>" +
      '<p class="mono" style="font-size:11px;color:var(--mute);margin-top:8px;letter-spacing:.14em">' +
      (idx + 1) + " / " + STEPS.length + "</p>" +
      "</div>" +
      '<button class="btn btn-lg btn-a" id="sbs-next" ' +
      (idx === STEPS.length - 1 ? "disabled" : "") + ">" +
      (idx === STEPS.length - 1 ? "完了" : "次のステップ →") + "</button>" +
      "</div></div>";

    document.getElementById("sbs-prev").onclick = function () {
      if (idx > 0) { sbsIdx = idx - 1; renderStepByStep(sbsIdx); }
    };
    document.getElementById("sbs-next").onclick = function () {
      if (idx < STEPS.length - 1) { sbsIdx = idx + 1; renderStepByStep(sbsIdx); }
    };
    c.querySelectorAll(".sbs-dot").forEach(function (d) {
      d.onclick = function () {
        sbsIdx = parseInt(d.dataset.jump, 10);
        renderStepByStep(sbsIdx);
      };
    });
  }

  // ─────────────────────────────────────
  // VIEW B: Article（記事ビュー：高可読性 / multi-photo grid right）
  // ─────────────────────────────────────
  function renderArticle() {
    var c = document.getElementById("view-article");
    var html = '<article class="article-view">';
    PHASES.forEach(function (ph) {
      var phaseSteps = STEPS.filter(function (s) { return s.ph === ph.n; });
      html +=
        '<header class="article-phase-h">' +
        '<span class="kicker" style="margin:0">PHASE ' + ph.n + " / 4 · " +
        ph.count + " STEPS" + (ph.time ? " · 標準 " + esc(ph.time) : "") + "</span>" +
        '<h2 class="sect-h" style="font-size:42px;margin-top:8px;margin-bottom:6px">' +
        esc(ph.name) +
        '<span style="color:var(--mute);font-weight:700;margin-left:14px;font-size:.5em;letter-spacing:.02em">' +
        esc(ph.en) + "</span></h2></header>";
      phaseSteps.forEach(function (s) {
        var photoGrid =
          s.imgs.length === 1
            ? '<div class="article-fig single">' + imgph(s.imgs[0]) + "</div>"
            : '<div class="article-fig fig-' + s.imgs.length + '">' +
              s.imgs.map(imgph).join("") + "</div>";
        html +=
          '<section class="article-step">' +
          '<p class="article-num">Step ' + pad2(s.n) +
          '<span class="article-imc">📷 ' + s.imgs.length + "</span></p>" +
          '<h3 class="article-title">' + esc(s.t) + "</h3>" +
          '<p class="article-desc">' + esc(s.d) + "</p>" +
          photoGrid +
          '<p class="article-cap mono">REQUIREMENT · ' + esc(s.note) + "</p>" +
          "</section>";
      });
    });
    html += "</article>";
    c.innerHTML = html;
  }

  // ─────────────────────────────────────
  // VIEW C: Quick Reference（ベテラン向け：横スクロール写真ストリップ）
  // ─────────────────────────────────────
  function renderReference() {
    var c = document.getElementById("view-ref");
    var totalImgs = STEPS.reduce(function (a, s) { return a + s.imgs.length; }, 0);
    var html =
      '<div class="ref-toolbar">' +
      '<input class="ref-search" id="ref-search" placeholder="🔍 ステップ・部材・キーワード（例：ラベル、USB、412g）" />' +
      '<span class="mono" style="font-size:11px;color:var(--mute);letter-spacing:.14em">全 ' +
      STEPS.length + " 工程 · " + totalImgs + " 写真</span></div>" +
      '<div class="ref-table">' +
      '<div class="ref-row ref-th"><span>#</span><span>PHASE</span>' +
      "<span>作業内容</span><span>写真</span><span>記録</span></div>";
    STEPS.forEach(function (s) {
      var ph = phaseOf(s);
      var thumbs = s.imgs
        .map(function (img) {
          var meta = KIND_META[img.k] || KIND_META.detail;
          return '<span class="ref-thumb ' + meta.cls + '" title="' + esc(img.l) + '"></span>';
        })
        .join("");
      var search = (s.t + " " + s.d + " " + s.note + " " +
        s.imgs.map(function (i) { return i.l; }).join(" ")).toLowerCase();
      html +=
        '<div class="ref-row" data-search="' + esc(search) + '">' +
        '<span class="mono ref-num">' + pad2(s.n) + "</span>" +
        '<span class="ref-phase ph-' + s.ph + '">P' + ph.n + "</span>" +
        '<span class="ref-title"><strong>' + esc(s.t) + "</strong>" +
        '<span class="ref-desc">' + esc(s.d) + "</span></span>" +
        '<span class="ref-imgstrip">' + thumbs +
        '<span class="ref-imc mono">📷 ' + s.imgs.length + "</span></span>" +
        '<span class="mono ref-note">' + esc(s.note) + "</span></div>";
    });
    html += "</div>";
    c.innerHTML = html;

    document.getElementById("ref-search").addEventListener("input", function (e) {
      var q = e.target.value.toLowerCase();
      c.querySelectorAll(".ref-row[data-search]").forEach(function (r) {
        r.style.display = !q || r.dataset.search.indexOf(q) !== -1 ? "" : "none";
      });
    });
  }

  // ─────────────────────────────────────
  // VIEW SWITCH
  // ─────────────────────────────────────
  var sbsIdx = 0;
  function switchView(mode) {
    document.querySelectorAll(".lt-btn").forEach(function (b) {
      b.classList.toggle("on", b.dataset.mode === mode);
    });
    document.querySelectorAll(".view-pane").forEach(function (p) {
      p.classList.toggle("on", p.id === "view-" + mode);
    });
    try { localStorage.setItem("manual-view", mode); } catch (e) {}
    if (mode === "step") renderStepByStep(sbsIdx);
    if (mode === "article") renderArticle();
    if (mode === "ref") renderReference();
  }

  document.querySelectorAll(".lt-btn").forEach(function (b) {
    b.onclick = function () { switchView(b.dataset.mode); };
  });

  // CSP-safe print button (the design used an inline onclick handler).
  var printBtn = document.getElementById("print-btn");
  if (printBtn) printBtn.onclick = function () { window.print(); };

  var saved;
  try { saved = localStorage.getItem("manual-view"); } catch (e) {}
  switchView(saved || "step");
})();
