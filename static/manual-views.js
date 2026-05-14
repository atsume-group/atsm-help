/* =====================================================
 * Manual Views — KIT-A1 28 steps × 3 layouts × multi-photo
 * Atsume THE HELP / Kitting OS
 * ===================================================== */

const PHASES = [
  { n:1, name:"準備",       en:"Preparation",            count:6, time:"4分" },
  { n:2, name:"物理組み立て", en:"Physical Build",         count:8, time:"5分" },
  { n:3, name:"ソフト導入",   en:"Software Provisioning",  count:8, time:"6分" },
  { n:4, name:"最終検査",     en:"Final Inspection",       count:6, time:"2分" },
];

// img kind: hero / detail / after / before / ok / dont
const STEPS = [
  // ════ PHASE 1 · 準備 ════
  { n:1, ph:1, t:"作業エリアの清掃と静電気対策", d:"机上の不要物を撤去 → 静電気マットの通電確認 → リストバンド装着。導電性のあるテーブルで作業すること。", note:"写真不要", imgs:[
    { l:"ESDマット 通電LED",   k:"hero"   },
    { l:"リストバンド着用",     k:"detail" },
    { l:"作業エリア完成図",     k:"after"  },
  ]},
  { n:2, ph:1, t:"SN-001 をスキャン", d:"アプリで本日割当のSNをスキャン。作業者ID（w-0042）が自動で紐付け。SN以外のラベル誤読は警告音。", note:"📷 Code-128 スキャン", imgs:[
    { l:"アプリ スキャン画面",   k:"hero"   },
    { l:"バーコード位置",       k:"detail" },
    { l:"紐付け完了表示",       k:"after"  },
  ]},
  { n:3, ph:1, t:"BOM全6点（A1〜A6）の受領確認", d:"部材ピッキングカートから個数 · 型番を目視チェック。不足があればここで申告し作業中断。", note:"写真不要", imgs:[
    { l:"BOM 6点 全景",         k:"hero"   },
    { l:"型番ラベル拡大",       k:"detail" },
    { l:"アプリ チェック画面",   k:"detail" },
  ]},
  { n:4, ph:1, t:"IoT Hub 本体（A2）の外観確認", d:"傷・凹みなし。本体側面のSNがアプリ表示と一致するか確認。一致しなければ予備個体へ。", note:"📷 必須 ×1", imgs:[
    { l:"本体全体（傷チェック）", k:"hero"   },
    { l:"側面 SN 拡大",         k:"detail" },
    { l:"アプリ SN 一致表示",    k:"after"  },
    { l:"❌ NG例 凹みあり",      k:"dont"   },
  ]},
  { n:5, ph:1, t:"SN/MACラベル（A6）の予備をホルダーへ", d:"予備ラベルは検査落ち時の再貼付用。2枚とも保管。台紙を捨てないこと。", note:"写真不要", imgs:[
    { l:"A6 ラベルシート",       k:"hero"   },
    { l:"ホルダー収納位置",     k:"after"  },
  ]},
  { n:6, ph:1, t:"ボックス（A1）開封と緩衝材の確認", d:"緩衝材2枚（上下）が破損なく入っているか確認。圧縮・割れがあれば交換。", note:"📷 必須 ×1", imgs:[
    { l:"開封前 ボックス天面",   k:"before" },
    { l:"開封後 緩衝材 2枚",     k:"hero"   },
    { l:"❌ NG例 緩衝材 割れ",   k:"dont"   },
  ]},

  // ════ PHASE 2 · 物理組み立て ════
  { n:7, ph:2, t:"底面緩衝材を所定位置に", d:"ロゴ刻印が下向き。ボックスの底面マークと一致。ズレ ±2mm 以内。", note:"写真不要", imgs:[
    { l:"底面緩衝材 向き",       k:"detail" },
    { l:"設置完了 全体",         k:"hero"   },
    { l:"❌ ロゴ上向き NG",      k:"dont"   },
  ]},
  { n:8, ph:2, t:"IoT Hub 本体（A2）を収納", d:"LEDインジケーターが手前。コネクタが奥側。傾き・浮き厳禁。", note:"📷 必須 ×1", imgs:[
    { l:"LED 手前向き 確認",     k:"detail" },
    { l:"コネクタ 奥側",         k:"detail" },
    { l:"収納完了 上面ビュー",   k:"hero"   },
    { l:"❌ 傾き NG例",          k:"dont"   },
  ]},
  { n:9, ph:2, t:"USB-Cケーブル（A4）を本体に仮接続", d:"ソフト導入フェーズで使用。本体側のみ差込、反対側はフリーにして上面へ出す。", note:"写真不要", imgs:[
    { l:"USB-C 本体側差込",      k:"detail" },
    { l:"フリー端 上面位置",     k:"after"  },
  ]},
  { n:10, ph:2, t:"ACアダプタ（A3）を所定スロットへ", d:"プラグは折り畳んだ状態。緩衝材の切欠きにフィット。突き出し禁止。", note:"写真不要", imgs:[
    { l:"プラグ 折り畳み状態",   k:"detail" },
    { l:"スロット収納完了",     k:"hero"   },
    { l:"❌ プラグ突出 NG",      k:"dont"   },
  ]},
  { n:11, ph:2, t:"ケーブルを束ねてサイドへ", d:"マジックテープバンド使用。たるみ・はみ出し禁止。3周以上は巻かない。", note:"写真不要", imgs:[
    { l:"バンドで束ねる",       k:"detail" },
    { l:"サイド収納完了",       k:"after"  },
  ]},
  { n:12, ph:2, t:"クイックスタートカード（A5）を投入", d:"カード版数 v3.2 を確認。古いバージョンは廃棄ボックスへ。文字面を上にして入れる。", note:"写真不要", imgs:[
    { l:"カード 版数 v3.2 確認", k:"detail" },
    { l:"投入完了 文字面上",     k:"after"  },
  ]},
  { n:13, ph:2, t:"上面緩衝材をかぶせる", d:"本体LED側に切欠きが来るよう向きに注意。切欠きが反対だと検査用LED目視ができない。", note:"写真不要", imgs:[
    { l:"切欠き位置 確認",       k:"detail" },
    { l:"設置完了 LED 見える",   k:"after"  },
    { l:"❌ 切欠き反対 NG",      k:"dont"   },
  ]},
  { n:14, ph:2, t:"ボックス全体の収まり確認・蓋仮閉じ", d:"蓋を閉じた状態でガタツキ・浮きがないか確認。検査前に再度開封する。", note:"📷 必須 ×1", imgs:[
    { l:"全体収まり 確認",       k:"hero"   },
    { l:"蓋 仮閉じ ガタなし",   k:"detail" },
    { l:"側面 浮きチェック",     k:"detail" },
  ]},

  // ════ PHASE 3 · ソフト導入 ════
  { n:15, ph:3, t:"蓋を再度開ける · USB-Cを治具側へ接続", d:"先ほどの仮接続のフリー端を、プロビジョニング治具に差込。治具のLEDが緑点灯。", note:"写真不要", imgs:[
    { l:"治具 USB-Cポート",     k:"detail" },
    { l:"接続後 緑LED 点灯",     k:"after"  },
    { l:"作業全体図",           k:"hero"   },
  ]},
  { n:16, ph:3, t:"アプリで「プロビジョニング開始」を実行", d:"本体LEDが青点滅 → ファーム書込開始。所要 約2分。途中で抜くと文鎮化のリスク。", note:"⏱ 自動記録", imgs:[
    { l:"アプリ 開始ボタン",     k:"hero"   },
    { l:"本体LED 青点滅",       k:"detail" },
    { l:"プログレスバー 進行",   k:"detail" },
    { l:"❌ 抜くな ⚠ 警告",      k:"dont"   },
  ]},
  { n:17, ph:3, t:"ファームウェアバージョン照合", d:"書込完了後、アプリに表示される版数（v4.18.2）が指示書と一致。不一致なら差戻し。", note:"📷 必須 ×1", imgs:[
    { l:"アプリ FW版数 表示",   k:"hero"   },
    { l:"指示書 期待値",         k:"detail" },
    { l:"一致 ✓ 表示",           k:"after"  },
  ]},
  { n:18, ph:3, t:"デバイス固有キーの注入", d:"サーバから自動取得。ワーカー画面にはキー本体は表示されない（IP保護）。完了は治具LED 緑3回点滅。", note:"🔒 自動", imgs:[
    { l:"アプリ 注入中 表示",   k:"hero"   },
    { l:"治具LED 緑3回点滅",     k:"after"  },
  ]},
  { n:19, ph:3, t:"MAC/IMEI をアプリへ自動取得", d:"本体からBluetooth経由で取得 → SN-001に自動紐付け。読取失敗時は手動入力モード。", note:"🔒 自動", imgs:[
    { l:"アプリ BT受信中",      k:"hero"   },
    { l:"取得値 表示画面",       k:"detail" },
    { l:"SN紐付け 完了",         k:"after"  },
  ]},
  { n:20, ph:3, t:"SN/MACラベル（A6 1枚目）を本体側面に貼付", d:"貼付位置はガイド線を遵守。気泡なし。剥がして貼り直しは1回まで。", note:"📷 必須 ×1", imgs:[
    { l:"ガイド線 位置",         k:"detail" },
    { l:"貼付完了 気泡なし",     k:"hero"   },
    { l:"❌ 気泡あり NG例",      k:"dont"   },
    { l:"❌ 位置ズレ NG例",      k:"dont"   },
  ]},
  { n:21, ph:3, t:"セルフテスト実行（自動 30秒）", d:"通信 · センサ · LED の3項目を本体側で自動チェック。Fail なら該当項目で停止。", note:"⏱ 自動", imgs:[
    { l:"アプリ テスト中",       k:"hero"   },
    { l:"3項目 PASS 表示",       k:"after"  },
  ]},
  { n:22, ph:3, t:"USB-Cケーブルを治具から外し、再度ボックスへ", d:"先のたるみ管理に注意。緩衝材は再度かぶせる。LED側切欠きを忘れず。", note:"写真不要", imgs:[
    { l:"治具側 取り外し",       k:"detail" },
    { l:"ケーブル再収納",       k:"detail" },
    { l:"緩衝材 再装着",         k:"after"  },
  ]},

  // ════ PHASE 4 · 最終検査 ════
  { n:23, ph:4, t:"ボックス本締め（蓋テープ）", d:"アジサシテープを天面中央に。ロゴ向きを指示書写真と一致。気泡なし。", note:"📷 必須 ×1", imgs:[
    { l:"テープ 中央位置",       k:"detail" },
    { l:"ロゴ向き 確認",         k:"detail" },
    { l:"完了 天面ビュー",       k:"hero"   },
  ]},
  { n:24, ph:4, t:"外箱SN/MACラベル（A6 2枚目）貼付", d:"外箱の指定位置（右下）。本体内のラベルと番号一致を確認。", note:"📷 必須 ×1", imgs:[
    { l:"外箱 右下 指定位置",   k:"detail" },
    { l:"貼付完了",             k:"after"  },
    { l:"番号一致 照合",         k:"detail" },
  ]},
  { n:25, ph:4, t:"ラベルSN/MACを最終スキャン照合", d:"アプリでスキャン → DB登録値と100%一致が必要。一致しなければPhase 3に差戻し。", note:"📷 Code-128", imgs:[
    { l:"スキャン作業 全体",     k:"hero"   },
    { l:"アプリ 一致 ✓",         k:"after"  },
  ]},
  { n:26, ph:4, t:"重量チェック（電子秤）", d:"規定 412g ±5g。範囲外は欠品 or 異物混入の疑い → 差戻し。秤の0点リセット忘れずに。", note:"⚖ 自動記録", imgs:[
    { l:"秤に乗せた状態",       k:"hero"   },
    { l:"表示 412g 拡大",       k:"detail" },
    { l:"アプリ PASS 表示",      k:"after"  },
  ]},
  { n:27, ph:4, t:"外観最終写真撮影（天面 · 側面 · 底面 3方向）", d:"アプリのガイドフレームに合わせて撮影。出荷後クレーム時の証拠になる。", note:"📷 必須 ×3", imgs:[
    { l:"天面 ガイド合わせ",     k:"hero"   },
    { l:"側面 撮影",             k:"detail" },
    { l:"底面 撮影",             k:"detail" },
    { l:"3枚 紐付け完了",         k:"after"  },
  ]},
  { n:28, ph:4, t:"「出荷OK」フラグを提出", d:"全27項目クリア時のみボタンが活性化。SN-001は出荷待機エリアへ移動。", note:"🚚 完了", imgs:[
    { l:"アプリ 出荷OKボタン",   k:"hero"   },
    { l:"出荷待機エリア 移動",   k:"after"  },
  ]},
];

// ── kind label / accent ──
const KIND_META = {
  hero:   { label:"HERO",    cls:"k-hero"   },
  detail: { label:"DETAIL",  cls:"k-detail" },
  after:  { label:"AFTER",   cls:"k-after"  },
  before: { label:"BEFORE",  cls:"k-before" },
  ok:     { label:"OK",      cls:"k-ok"     },
  dont:   { label:"DON'T",   cls:"k-dont"   },
};

function imgph(img) {
  const meta = KIND_META[img.k] || KIND_META.detail;
  return `<div class="imgph2 ${meta.cls}">
    <span class="imgph2-tag">${meta.label}</span>
    <span class="imgph2-label">${img.l}</span>
  </div>`;
}

// ─────────────────────────────────────
// VIEW A: Step-by-step（新人向け：1工程 / 大きく / 複数写真）
// ─────────────────────────────────────
function renderStepByStep(idx) {
  const c = document.getElementById('view-step');
  const s = STEPS[idx];
  const ph = PHASES[s.ph - 1];
  const hero = s.imgs[0];
  const rest = s.imgs.slice(1);

  c.innerHTML = `
    <div class="sbs-stage">
      <div class="sbs-hdr">
        <span class="kicker" style="margin:0"><span class="dot dot-a"></span>PHASE ${ph.n} / 4 · ${ph.name} — ${ph.en}</span>
        <span class="mono" style="font-size:12px;color:var(--mute);letter-spacing:.12em">STEP ${String(s.n).padStart(2,'0')} / 28 · 写真 ${s.imgs.length}枚</span>
      </div>

      <div class="sbs-body">
        <div class="sbs-gallery">
          <div class="sbs-hero">${imgph(hero)}</div>
          ${rest.length ? `<div class="sbs-thumbs">${rest.map(imgph).join('')}</div>` : ''}
        </div>
        <div class="sbs-text">
          <h3 class="sub-h" style="font-size:30px;line-height:1.22;margin-bottom:18px">${s.t}</h3>
          <p class="body" style="font-size:16.5px;line-height:1.85;max-width:44ch">${s.d}</p>
          <div class="sbs-req">
            <p class="eyebrow" style="margin-bottom:4px;color:var(--accent)">REQUIREMENT</p>
            <p class="mono" style="font-size:13px;font-weight:700">${s.note}</p>
          </div>
        </div>
      </div>

      <div class="sbs-nav">
        <button class="btn btn-lg" id="sbs-prev" ${idx === 0 ? 'disabled' : ''}>← 前のステップ</button>
        <div class="sbs-progress">
          <div class="sbs-dots">${STEPS.map((_, i) => `<span class="sbs-dot ${i === idx ? 'on' : ''} ${i < idx ? 'done' : ''}" data-jump="${i}" title="STEP ${i + 1}"></span>`).join('')}</div>
          <p class="mono" style="font-size:11px;color:var(--mute);margin-top:8px;letter-spacing:.14em">${idx + 1} / ${STEPS.length}</p>
        </div>
        <button class="btn btn-lg btn-a" id="sbs-next" ${idx === STEPS.length - 1 ? 'disabled' : ''}>${idx === STEPS.length - 1 ? '完了' : '次のステップ →'}</button>
      </div>
    </div>`;

  document.getElementById('sbs-prev').onclick = () => { if (idx > 0) { sbsIdx = idx - 1; renderStepByStep(sbsIdx); }};
  document.getElementById('sbs-next').onclick = () => { if (idx < STEPS.length - 1) { sbsIdx = idx + 1; renderStepByStep(sbsIdx); }};
  c.querySelectorAll('.sbs-dot').forEach(d => d.onclick = () => { sbsIdx = parseInt(d.dataset.jump, 10); renderStepByStep(sbsIdx); });
}

// ─────────────────────────────────────
// VIEW B: Article（記事ビュー：高可読性 / multi-photo grid right）
// ─────────────────────────────────────
function renderArticle() {
  const c = document.getElementById('view-article');
  let html = '<article class="article-view">';
  PHASES.forEach(ph => {
    const phaseSteps = STEPS.filter(s => s.ph === ph.n);
    html += `
      <header class="article-phase-h">
        <span class="kicker" style="margin:0">PHASE ${ph.n} / 4 · ${ph.count} STEPS · 標準 ${ph.time}</span>
        <h2 class="sect-h" style="font-size:42px;margin-top:8px;margin-bottom:6px">${ph.name}<span style="color:var(--mute);font-weight:700;margin-left:14px;font-size:.5em;letter-spacing:.02em">${ph.en}</span></h2>
      </header>`;
    phaseSteps.forEach(s => {
      // photos arranged: 1 large + N small (grid)
      const photoGrid = s.imgs.length === 1
        ? `<div class="article-fig single">${imgph(s.imgs[0])}</div>`
        : `<div class="article-fig fig-${s.imgs.length}">${s.imgs.map(imgph).join('')}</div>`;
      html += `
        <section class="article-step">
          <p class="article-num">Step ${String(s.n).padStart(2,'0')}<span class="article-imc">📷 ${s.imgs.length}</span></p>
          <h3 class="article-title">${s.t}</h3>
          <p class="article-desc">${s.d}</p>
          ${photoGrid}
          <p class="article-cap mono">REQUIREMENT · ${s.note}</p>
        </section>`;
    });
  });
  html += '</article>';
  c.innerHTML = html;
}

// ─────────────────────────────────────
// VIEW C: Quick Reference（ベテラン向け：横スクロール写真ストリップ）
// ─────────────────────────────────────
function renderReference() {
  const c = document.getElementById('view-ref');
  let html = `
    <div class="ref-toolbar">
      <input class="ref-search" id="ref-search" placeholder="🔍 ステップ・部材・キーワード（例：ラベル、USB、412g）" />
      <span class="mono" style="font-size:11px;color:var(--mute);letter-spacing:.14em">全 28 工程 · ${STEPS.reduce((a, s) => a + s.imgs.length, 0)} 写真 · 標準 17分</span>
    </div>
    <div class="ref-table">
      <div class="ref-row ref-th">
        <span>#</span>
        <span>PHASE</span>
        <span>作業内容</span>
        <span>写真</span>
        <span>記録</span>
      </div>`;
  STEPS.forEach(s => {
    const ph = PHASES[s.ph - 1];
    const thumbs = s.imgs.map(img => `<span class="ref-thumb ${KIND_META[img.k].cls}" title="${img.l}"></span>`).join('');
    html += `
      <div class="ref-row" data-search="${(s.t + ' ' + s.d + ' ' + s.note + ' ' + s.imgs.map(i => i.l).join(' ')).toLowerCase()}">
        <span class="mono ref-num">${String(s.n).padStart(2,'0')}</span>
        <span class="ref-phase ph-${s.ph}">P${ph.n}</span>
        <span class="ref-title">
          <strong>${s.t}</strong>
          <span class="ref-desc">${s.d}</span>
        </span>
        <span class="ref-imgstrip">${thumbs}<span class="ref-imc mono">📷 ${s.imgs.length}</span></span>
        <span class="mono ref-note">${s.note}</span>
      </div>`;
  });
  html += '</div>';
  c.innerHTML = html;

  document.getElementById('ref-search').addEventListener('input', e => {
    const q = e.target.value.toLowerCase();
    c.querySelectorAll('.ref-row[data-search]').forEach(r => {
      r.style.display = !q || r.dataset.search.includes(q) ? '' : 'none';
    });
  });
}

// ─────────────────────────────────────
// VIEW SWITCH
// ─────────────────────────────────────
let sbsIdx = 0;
function switchView(mode) {
  document.querySelectorAll('.lt-btn').forEach(b => b.classList.toggle('on', b.dataset.mode === mode));
  document.querySelectorAll('.view-pane').forEach(p => p.classList.toggle('on', p.id === 'view-' + mode));
  localStorage.setItem('manual-view', mode);
  if (mode === 'step')    renderStepByStep(sbsIdx);
  if (mode === 'article') renderArticle();
  if (mode === 'ref')     renderReference();
}

document.querySelectorAll('.lt-btn').forEach(b => b.onclick = () => switchView(b.dataset.mode));
const saved = localStorage.getItem('manual-view') || 'step';
switchView(saved);
