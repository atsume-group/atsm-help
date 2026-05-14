// manual-toggle.js — Step / Article / Quick-Reference layout switch.
//
// Progressive enhancement only: every step is server-rendered and fully
// readable with JavaScript disabled. This just sets `data-view` on the root
// (CSS does the rest) and remembers the choice in localStorage.
(function () {
  "use strict";

  var root = document.getElementById("manual-root");
  if (!root) return;

  var STORAGE_KEY = "manual-view";
  var buttons = root.querySelectorAll(".view-btn");

  function apply(view) {
    if (!view) return;
    root.setAttribute("data-view", view);
    buttons.forEach(function (btn) {
      var selected = btn.getAttribute("data-view") === view;
      btn.setAttribute("aria-selected", selected ? "true" : "false");
    });
    try {
      localStorage.setItem(STORAGE_KEY, view);
    } catch (e) {
      /* storage unavailable — non-fatal */
    }
  }

  buttons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      apply(btn.getAttribute("data-view"));
    });
  });

  var saved = null;
  try {
    saved = localStorage.getItem(STORAGE_KEY);
  } catch (e) {
    /* ignore */
  }
  if (saved) apply(saved);
})();
