// font-load.js — promote the Google Fonts stylesheet from media="print"
// (non-render-blocking) to media="all" once the document is parsed.
//
// This keeps the cross-origin font request off the critical render path:
// the page paints immediately with system-font fallbacks, then the web fonts
// swap in (the font URL carries `display=swap`). CSP-safe — this is a static
// script served from /static, not an inline event handler.
(function () {
  "use strict";
  var link = document.getElementById("gfonts");
  if (link) link.media = "all";
})();
