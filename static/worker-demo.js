/* worker-demo.js — interactive demo of the worker's smartphone checklist screen.
 * Drives the phone mockup on /admin/worker: tap items, complete steps, watch
 * the progress bar move, hit the photo-required gate and the stall alert, and
 * reach 28/28 ship_ready. No dependencies, CSP-safe (script-src 'self').
 */
(function () {
  "use strict";

  var TOTAL = 28;
  var DONE_BEFORE = 24; // STEP 1–24 already completed before the demo starts

  var STEPS = [
    {
      n: 25,
      title: "梱包前の最終目視チェック",
      items: [
        { t: "本体に傷・汚れがないか確認", d: "正面・側面・底面を目視" },
        { t: "通電ランプが正常に点灯", d: "緑点灯を確認" },
      ],
    },
    {
      n: 26,
      title: "付属品を同梱する",
      items: [
        { t: "USB-Cケーブル(1m)を1本入れる", d: "袋のまま箱へ" },
        { t: "クイックガイドを同梱", d: "撮影してSNに紐付け", photo: true },
      ],
    },
    {
      n: 27,
      title: "ラベルとSNの照合",
      items: [
        { t: "製品ラベルのSNを読み取る", d: "スキャンで自動照合" },
        { t: "表示中のSNと一致を確認", d: "不一致ならここで止まる" },
      ],
    },
    {
      n: 28,
      title: "箱を閉じて封印",
      items: [
        { t: "緩衝材の最終位置を確認", d: "隙間がないか" },
        { t: "封印テープを貼付して完了", d: "ロゴ位置に合わせて" },
      ],
    },
  ];

  var NARR = {
    intro:
      "作業者は本日割り当てられた SN-001 をスキャン済み。STEP 25 から再開します。下のチェック項目をタップしてみてください。",
    25: "STEP 25 完了。チェックを1つ押すたびに、生産管理ダッシュボードの進捗バーが即座に動きます。",
    26: "STEP 26 は写真が必須の工程。📷 が付いた項目は撮影しないと完了にできません — 証跡が残らない作業は「済」にできない仕組みです。",
    27: "STEP 27 でSNを照合。表示中のSNとスキャン結果が違えばここで作業が止まり、取り違えが出荷前に防がれます。",
    done:
      "28 / 28 — 全項目に証跡が揃い、ステータスが ship_ready に変わりました。これで初めて出荷OK。抜け道はありません。この1台は作業者 w-0042 田中さんの実績として記録されます。",
    stall:
      "手が15分止まると、本人が声を上げる前にリーダーへ自動通知。生産管理ダッシュボードの「滞留 ▲」が +1 されます。新人ほど早くフォローが届く設計です。",
  };

  var $ = function (id) {
    return document.getElementById(id);
  };
  var phone = $("wd-phone");
  if (!phone) return;

  var elSn = $("wd-sn"),
    elStepLabel = $("wd-steplabel"),
    elStepTitle = $("wd-steptitle"),
    elList = $("wd-list"),
    elDoneBtn = $("wd-donebtn"),
    elPbFill = $("wd-pbfill"),
    elPbText = $("wd-pbtext"),
    elBanner = $("wd-banner"),
    elNarr = $("wd-narr"),
    elDots = $("wd-dots");

  var idx, checked, finished;

  function progressSteps() {
    if (finished) return TOTAL;
    var within = checked.filter(Boolean).length / checked.length;
    return DONE_BEFORE + idx + within;
  }

  function paintProgress() {
    var p = progressSteps();
    elPbFill.style.width = (p / TOTAL) * 100 + "%";
    elPbText.textContent = Math.round(p) + " / " + TOTAL;
    elPbFill.classList.toggle("pos", finished);
  }

  function paintDots() {
    var html = "";
    for (var i = 0; i < STEPS.length; i++) {
      var cls = i < idx || finished ? "done" : i === idx ? "cur" : "";
      html += '<span class="wd-dot ' + cls + '">' + STEPS[i].n + "</span>";
    }
    elDots.innerHTML = html;
  }

  function allChecked() {
    return checked.every(Boolean);
  }

  function renderList() {
    var step = STEPS[idx];
    elList.innerHTML = "";
    step.items.forEach(function (item, i) {
      var row = document.createElement("button");
      row.type = "button";
      row.className = "kb" + (checked[i] ? " done" : "");

      var box = document.createElement("span");
      box.className = "kb-box";

      var body = document.createElement("div");
      body.className = "kb-body";
      var t = document.createElement("p");
      t.className = "kb-t";
      t.textContent = item.t;
      var d = document.createElement("p");
      d.className = "kb-d";
      d.textContent = (item.photo ? "📷 " : "") + item.d;
      body.appendChild(t);
      body.appendChild(d);

      row.appendChild(box);
      row.appendChild(body);
      row.addEventListener("click", function () {
        onCheck(i, row, item);
      });
      elList.appendChild(row);
    });
  }

  function onCheck(i, row, item) {
    if (checked[i] || finished) return;
    if (item.photo) {
      row.classList.add("wd-shooting");
      window.setTimeout(function () {
        row.classList.remove("wd-shooting");
        checked[i] = true;
        row.classList.add("done");
        afterCheck();
      }, 650);
    } else {
      checked[i] = true;
      row.classList.add("done");
      afterCheck();
    }
  }

  function afterCheck() {
    paintProgress();
    // Resuming work clears a standing stall alert.
    if (elBanner.classList.contains("wd-banner-warn")) elBanner.hidden = true;
    elDoneBtn.disabled = !allChecked();
    elDoneBtn.classList.toggle("ready", allChecked());
  }

  function completeStep() {
    if (!allChecked() || finished) return;
    var step = STEPS[idx];
    if (idx === STEPS.length - 1) {
      finished = true;
      paintProgress();
      paintDots();
      showDone();
      return;
    }
    setNarr(NARR[step.n]);
    idx++;
    checked = STEPS[idx].items.map(function () {
      return false;
    });
    renderStep();
  }

  function renderStep() {
    var step = STEPS[idx];
    elStepLabel.textContent = "STEP " + step.n + " / " + TOTAL;
    elStepTitle.textContent = step.title;
    elBanner.hidden = true;
    elDoneBtn.hidden = false;
    elDoneBtn.disabled = true;
    elDoneBtn.classList.remove("ready");
    elDoneBtn.textContent = "STEP " + step.n + " を完了 →";
    renderList();
    paintProgress();
    paintDots();
  }

  function showDone() {
    elList.innerHTML = "";
    elDoneBtn.hidden = true;
    elStepLabel.textContent = "COMPLETE";
    elStepTitle.textContent = "全 28 工程 完了";
    elBanner.hidden = false;
    elBanner.className = "wd-banner wd-banner-ok";
    elBanner.innerHTML =
      '<p class="wd-banner-t">✅ 28 / 28 — ship_ready</p>' +
      '<p class="wd-banner-d">出荷OK。SN-001 は作業実績として記録されました。</p>';
    setNarr(NARR.done);
  }

  function simulateStall() {
    if (finished) return;
    elBanner.hidden = false;
    elBanner.className = "wd-banner wd-banner-warn";
    elBanner.innerHTML =
      '<p class="wd-banner-t">⚠ 15分 停滞 — リーダーに通知済み</p>' +
      '<p class="wd-banner-d">w-0042 / SN-001 / STEP ' +
      STEPS[idx].n +
      " で停止中</p>";
    setNarr(NARR.stall);
  }

  function setNarr(text) {
    elNarr.textContent = text;
    elNarr.classList.remove("wd-narr-flash");
    void elNarr.offsetWidth; // restart the flash animation
    elNarr.classList.add("wd-narr-flash");
  }

  function reset() {
    idx = 0;
    finished = false;
    checked = STEPS[0].items.map(function () {
      return false;
    });
    elSn.textContent = "SN-001";
    renderStep();
    setNarr(NARR.intro);
  }

  elDoneBtn.addEventListener("click", completeStep);
  var stallBtn = $("wd-stall"),
    resetBtn = $("wd-reset");
  if (stallBtn) stallBtn.addEventListener("click", simulateStall);
  if (resetBtn) resetBtn.addEventListener("click", reset);

  reset();
})();
