/* admin-tour.js — first-run guided tour for the 生産管理 (demo) dashboard.
 * Walks a first-time user through each dashboard section with a spotlight
 * + tooltip. Auto-starts once per browser; re-runnable from the header
 * button. No dependencies, CSP-safe (script-src 'self').
 */
(function () {
  "use strict";

  var SEEN_KEY = "atsm-admin-tour-seen-v1";
  var PAD = 10; // spotlight padding around the target
  var GAP = 14; // gap between spotlight and tooltip

  // Tour steps are declared on the page via [data-tour-title] / [data-tour-body],
  // collected in DOM order.
  var targets = Array.prototype.slice.call(
    document.querySelectorAll("[data-tour-title]")
  );
  var launcher = document.querySelector("[data-tour-launch]");
  if (!targets.length) return;

  var spot, tip, idx, onResize;

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function buildChrome() {
    spot = document.createElement("div");
    spot.className = "tour-spot";

    tip = document.createElement("div");
    tip.className = "tour-tip";
    tip.setAttribute("role", "dialog");
    tip.setAttribute("aria-live", "polite");

    document.body.appendChild(spot);
    document.body.appendChild(tip);
  }

  function teardown() {
    if (spot) spot.remove();
    if (tip) tip.remove();
    spot = tip = null;
    if (onResize) window.removeEventListener("resize", onResize);
    try {
      localStorage.setItem(SEEN_KEY, "1");
    } catch (e) {
      /* private mode — tour just re-runs next visit */
    }
  }

  function render() {
    var el = targets[idx];
    if (!el) return teardown();

    el.scrollIntoView({ block: "center", behavior: "smooth" });

    // Position after the smooth scroll settles.
    window.setTimeout(function () {
      var r = el.getBoundingClientRect();
      var top = r.top + window.scrollY - PAD;
      var left = r.left + window.scrollX - PAD;
      var w = r.width + PAD * 2;
      var h = r.height + PAD * 2;

      spot.style.top = top + "px";
      spot.style.left = left + "px";
      spot.style.width = w + "px";
      spot.style.height = h + "px";

      tip.innerHTML =
        '<div class="tt-k">ガイドツアー</div>' +
        '<div class="tt-t"></div>' +
        '<div class="tt-b"></div>' +
        '<div class="tt-nav">' +
        '<span class="tt-dots"></span>' +
        '<span class="tt-btns">' +
        '<button type="button" class="tt-skip">終了</button>' +
        '<button type="button" class="tt-prev">前へ</button>' +
        '<button type="button" class="tt-next"></button>' +
        "</span></div>";
      tip.querySelector(".tt-t").textContent = el.getAttribute("data-tour-title");
      tip.querySelector(".tt-b").textContent = el.getAttribute("data-tour-body");
      tip.querySelector(".tt-dots").textContent =
        idx + 1 + " / " + targets.length;
      var last = idx === targets.length - 1;
      tip.querySelector(".tt-next").textContent = last ? "完了" : "次へ";
      var prevBtn = tip.querySelector(".tt-prev");
      if (idx === 0) prevBtn.style.display = "none";

      prevBtn.addEventListener("click", function () {
        idx--;
        render();
      });
      tip.querySelector(".tt-next").addEventListener("click", function () {
        if (last) return teardown();
        idx++;
        render();
      });
      tip.querySelector(".tt-skip").addEventListener("click", teardown);

      // Place the tooltip below the spotlight, or above if it would overflow.
      var tr = tip.getBoundingClientRect();
      var below = top + h + GAP;
      var aboveSpace = r.top;
      var tipTop =
        aboveSpace > tr.height + GAP + 16 &&
        below + tr.height > window.scrollY + window.innerHeight
          ? top - tr.height - GAP
          : below;
      var tipLeft = clamp(
        left,
        window.scrollX + 16,
        window.scrollX + window.innerWidth - tr.width - 16
      );
      tip.style.top = tipTop + "px";
      tip.style.left = tipLeft + "px";
    }, 320);
  }

  function start() {
    idx = 0;
    if (!spot) {
      buildChrome();
      onResize = function () {
        if (spot) render();
      };
      window.addEventListener("resize", onResize);
    }
    render();
  }

  if (launcher) launcher.addEventListener("click", start);

  // Auto-start once per browser, after layout settles.
  var seen;
  try {
    seen = localStorage.getItem(SEEN_KEY);
  } catch (e) {
    seen = null;
  }
  if (!seen) window.setTimeout(start, 600);
})();
