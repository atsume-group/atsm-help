# Step 0 ── ディレクトリ構成 & アーキテクチャ合意

> Atsume THE HELP / Kitting OS — Rust + Axum + Askama + SQLx + tracing + PostgreSQL + Fly.io

---

## 確定事項

| # | 論点 | 採用 |
|---|---|---|
| 1 | 納品形式 | 実ファイル＋チャット解説の両方 |
| 2 | UI | Phase 0 から BOLD 完全継承（`bold.css` + `portal.css`） |
| 3 | 認証 | **B案：PIN + QR 併用**（PIN 先行実装、QR は ID プリフィル用に後付け差込） |
| 4 | マニュアル本文 | **G2案：別 GitHub リポジトリ + 起動時 clone + Webhook reload** |
| 5 | 画像 | マニュアル画像 = `kitting-manuals` リポジトリ同梱、作業時写真証跡 = Fly Volume（DB は sha256 と相対パスのみ保持） |
| 6 | マルチテナント | `tenant_id` を最初から全テーブルに仕込む（Phase 3 で SaaS 化しても DDL 変更不要） |
| 7 | リージョン | NRT（東京）プライマリ、Phase 2 から NRT 増設 |
| 8 | ライブラリ | Axum + Askama + SQLx + tracing + PostgreSQL でロック |

---

## 設計原則

1. **クリーンアーキテクチャ4層**（domain → application → infrastructure → presentation）。依存は内向き一方通行。
2. **ポカヨケ（ship_ready 判定）は `domain` の純関数**として隔離。HTTP・DB を一切知らない設計で、単体テストが容易、Phase 0→1→2 移行で書き換え不要。
3. **Phase 0/1/2 は同一バイナリ・同一テンプレート資産で共存**。Phase 0 はマニュアル閲覧のみで動作可（最速で現場へ）。
4. **マニュアル本文は外部リポジトリ管理**。コードのデプロイサイクルと切り離し、PR レビューで「2名承認」を担保。

---

## ディレクトリツリー

```
kitting-system/                            ── アプリ本体（このリポジトリ）
├── Cargo.toml
├── rust-toolchain.toml
├── fly.toml
├── Dockerfile
├── .dockerignore
├── .env.example
├── README.md
│
├── src/
│   ├── main.rs                            # tracing init → config → axum::serve
│   ├── config.rs                          # 環境変数 / Secrets 読込
│   ├── error.rs                           # AppError (thiserror) + IntoResponse
│   ├── telemetry.rs                       # tracing-subscriber, JSON ログ
│   │
│   ├── domain/                            # ① ドメイン層（I/O 依存ゼロ・純粋）
│   │   ├── mod.rs
│   │   ├── ids.rs                         # Newtype: SerialNo, KitId, WorkerId, TenantId, ManualRef
│   │   ├── kit.rs                         # Kit, ManualVersion, Step（値オブジェクト）
│   │   ├── unit.rs                        # Unit（SN 集約ルート）, UnitStatus
│   │   ├── worker.rs                      # Worker（PIN は infra で検証）
│   │   ├── progress.rs                    # StepCheck, Evidence
│   │   ├── poka_yoke.rs                   # ★ ship_ready 判定の核
│   │   └── settlement.rs                  # Phase 2: Price, Coefficient, Invoice 雛形
│   │
│   ├── application/                       # ② ユースケース層（ドメイン組合せ）
│   │   ├── mod.rs
│   │   ├── view_manual.rs                 # Phase 0
│   │   ├── start_unit.rs                  # Phase 1: SN 紐付け
│   │   ├── record_check.rs                # Phase 1: ステップチェック保存
│   │   ├── complete_unit.rs               # Phase 1: 出荷OK（ポカヨケゲート）
│   │   ├── list_floor.rs                  # 管理者：仕掛中一覧
│   │   └── ports.rs                       # trait ManualRepo / UnitRepo / ProgressRepo / Clock
│   │
│   ├── infrastructure/                    # ③ 外界接続
│   │   ├── mod.rs
│   │   ├── db.rs                          # PgPool + sqlx::migrate!
│   │   ├── time.rs                        # SystemClock 実装
│   │   ├── auth/
│   │   │   ├── mod.rs
│   │   │   ├── pin.rs                     # Argon2id ハッシュ・検証・5回失敗で15分ロック
│   │   │   ├── qr_token.rs                # HMAC + exp 署名 QR トークン
│   │   │   └── session.rs                 # cookie セッション（HttpOnly, SameSite=Lax）
│   │   ├── content/                       # ★ GitHub からマニュアル取り込み
│   │   │   ├── mod.rs
│   │   │   ├── git_loader.rs              # 起動時 clone --depth 1 / pull
│   │   │   ├── webhook_verify.rs          # GitHub webhook 署名検証
│   │   │   └── manifest.rs                # manifest.toml パース
│   │   ├── photo_store.rs                 # Fly Volume への保存 + sha256
│   │   └── repository/
│   │       ├── mod.rs
│   │       ├── manual_repo_pg.rs
│   │       ├── unit_repo_pg.rs
│   │       ├── progress_repo_pg.rs
│   │       └── worker_repo_pg.rs
│   │
│   ├── presentation/                      # ④ HTTP/HTML 層
│   │   ├── mod.rs
│   │   ├── router.rs                      # 全ルーター合流
│   │   ├── state.rs                       # AppState
│   │   ├── middleware/
│   │   │   ├── tenant.rs                  # Host or path から TenantId 注入
│   │   │   ├── auth.rs                    # session → WorkerId/AdminId
│   │   │   └── trace_id.rs                # X-Request-Id を span へ
│   │   ├── phase0/                        # ★ 認証：テナント共通 PIN のみ
│   │   │   ├── mod.rs
│   │   │   ├── pin_gate.rs                # GET/POST /pin
│   │   │   └── manual_view.rs             # GET /m/:kit/:version
│   │   ├── phase1/                        # ★ 認証：ワーカー個別 PIN + QR 補助
│   │   │   ├── mod.rs
│   │   │   ├── login.rs                   # POST /work/login (worker_id + PIN)
│   │   │   ├── qr_redeem.rs               # GET  /work/qr/:token （QR で ID プリフィル）
│   │   │   ├── unit_work.rs               # GET  /work/sn/:sn
│   │   │   ├── step_check.rs              # POST /work/sn/:sn/step/:n  ← htmx partial
│   │   │   └── ship.rs                    # POST /work/sn/:sn/ship    ← ポカヨケゲート
│   │   ├── admin/                         # ★ 管理者画面
│   │   │   ├── mod.rs
│   │   │   ├── dashboard.rs               # GET /admin
│   │   │   ├── audit.rs                   # GET /admin/audit
│   │   │   └── settlement.rs              # Phase 2 雛形
│   │   └── webhook.rs                     # POST /webhook/manual-reload (GitHub)
│   │
│   └── templates/                         # Askama テンプレ（コンパイル時検査）
│       ├── _layout.html                   # bold.css + portal.css + portal-nav 読込
│       ├── _macros.html                   # status_strip, kb_checkbox, phase_h etc.
│       ├── phase0/
│       │   ├── pin_gate.html
│       │   └── manual.html
│       ├── phase1/
│       │   ├── login.html
│       │   ├── unit_work.html             # 上：マニュアル / 下：チェックリスト
│       │   ├── _step_row.html             # htmx partial（1チェック分）
│       │   └── _ship_btn.html             # htmx partial（ship_ready 状態）
│       └── admin/
│           ├── dashboard.html
│           └── audit.html
│
├── migrations/                            # sqlx-cli
│   ├── 0001_phase1_core.sql               # tenants, kits, manual_versions, steps, workers, units, unit_progress, evidence
│   ├── 0002_audit_log.sql                 # audit_events（10年保持）
│   └── 0003_phase2_settlement.sql         # prices, coefficients, invoices, invoice_lines
│
├── static/                                # 配信用静的資産
│   ├── bold.css                           # 既存 portal の bold.css をそのまま
│   ├── portal.css
│   ├── theme.js
│   └── htmx.min.js
│
└── tests/                                 # 結合テスト（sqlx::test + testcontainers）
    ├── poka_yoke_integration.rs           # 27/28 では ship_ready=false の証明
    └── phase0_view.rs


atsume-group/atsm-help-kitting-manuals/                    ── マニュアル本文（別 GitHub リポジトリ）
└── kits/
    └── kit-a1/
        ├── manifest.toml                  # KIT 仕様 + 28 ステップ定義
        ├── images/step-04.jpg ...
        └── docs/safety.md
```

---

## ルーティング戦略

> `/m/...` は Phase 0 ルーター（テナント PIN のみ）、`/work/...` は Phase 1 ルーター（ワーカー PIN + QR）、`/admin/...` は管理者ルーター。すべて同じ `_layout.html` / Askama マクロを共有するため、Phase 0 をリリース後も Phase 1 をシームレスに被せられる。

```rust
// presentation/router.rs（概念）
Router::new()
    .nest("/m",       phase0_router())                        // 認証：tenant PIN
    .nest("/work",    phase1_router().layer(worker_auth))     // 認証：worker session
    .nest("/admin",   admin_router().layer(admin_auth))       // 認証：admin session
    .route("/webhook/manual-reload", post(webhook::reload))   // GitHub webhook
    .nest_service("/static", ServeDir::new("static"))
    .layer(tenant_mw)
    .layer(trace_id_mw)
    .with_state(app_state)
```

**Phase 0 → Phase 1 移行のシームレス性**：
1. Phase 0 は `phase0_router()` のみ有効化（DB は read-only でも動く）。
2. Phase 1 リリース時は `phase1_router()` を `nest` で追加するだけ。Phase 0 の URL は壊さない。
3. Phase 2 は `admin_router()` 内に `settlement.rs` を増やすだけ。`migrations/0003_*` で DDL 拡張。

---

## マニュアルコンテンツの取り込みフロー

```
[ kitting-manuals repo (GitHub) ]
        │
        │  ① 起動時に depth=1 で git clone → /data/manuals
        │  ② 改版 PR がマージされる
        │  ③ GitHub Webhook → POST /webhook/manual-reload
        │     (X-Hub-Signature-256 検証)
        ▼
[ kitting-system (Fly Machine) ]
        │
        │  git pull --rebase
        │  manifest.toml をパースしてメモリにロード
        │  DB の manual_versions.public_ref を更新
        ▼
[ ワーカー端末 / 管理者ブラウザ ]
```

- **DB が持つもの**：`kit_id` `manual_ref`（git tag、例 `kit-a1-v3.2`）`public_state`（draft/published/archived）`published_at`
- **ファイルが持つもの**：本文 Markdown、ステップ TOML、画像

---

## マニュアル改版を GitHub PR レビューで管理する

> 紙運用時代の「メール添付・属人改版」を完全撤廃。**改版は必ず PR**、**マージは必ず2名承認**、**反映は Webhook で即時**。これ自体が IP 保護とポカヨケになる。

### 運用ルール（リポジトリ設定で強制）

| 仕組み | 設定 | 効果 |
|---|---|---|
| **CODEOWNERS** | `kits/* @atsume/ops-lead @atsume/quality-lead` | マニュアル改版には必ず指定2名のレビューが必要 |
| **Branch Protection** | `main`: ① PR 必須 ② 2 approving reviews ③ status checks 必須 ④ Dismiss stale reviews | 直接 push 禁止・承認後の変更で再レビュー |
| **PR Template** | `.github/PULL_REQUEST_TEMPLATE.md` | チェック必須項目：安全性／写真品質／手順整合／版数／影響KIT |
| **GitHub Actions** | `manifest.toml` 構文 lint、ステップ番号の連続性チェック、旧版との差分要約コメント | 機械的に検出可能なミスは人間レビューに上げない |
| **Required signers** | merge コミットへの GPG 署名要求（任意） | 監査要件への備え |

### PR ライフサイクル

```
draft PR open
  │  ① 編集者（PM / OPS）がマニュアル変更
  │
  │  ─ GitHub Actions ─
  │     ・ TOML syntax / required fields
  │     ・ step_no が 1..N で連続か
  │     ・ images/ の画像が manifest から参照されているか
  │     ・ 旧版との変更点を bot がコメント
  │
review requested
  │  ② OPS Lead が手順整合をレビュー
  │  ③ Quality Lead が写真・安全性をレビュー
  │  ④ 2 approvals 揃う
  │
merged to main
  │  ⑤ GitHub Webhook → POST /webhook/manual-reload
  │     X-Hub-Signature-256 を HMAC で検証
  │
server pull
  │  ⑥ git pull --rebase, manifest.toml 再パース
  │  ⑦ DB: manual_versions に新 git tag を upsert、public_state='published'
  │  ⑧ audit_events に記録：
  │       { actor: github-webhook,
  │         event: manual_published,
  │         pr_number, merge_sha,
  │         approvers: [...], tag: "kit-a1-v3.2" }
  │
live for workers
```

### 管理画面側で見えるもの（Phase 1 から / 任意）

`presentation/admin/manual_review.rs` で GitHub API を叩き、以下を表示：

- **レビュー中の PR 一覧**（タイトル・編集者・経過時間・現在の approvals）
- **直近の改版履歴**（PR#・タグ・マージSHA・approvers・公開日時）
- **「現在のFloor で使用中の版」と「最新公開版」の差分** → 古いまま動いている SN を警告

これにより、責任者は **「いま誰が何のレビュー待ちか」「ライン上に旧版が残っていないか」** を一画面で把握できる。

### 副次効果

1. **IP 保護** — マニュアル本文は GitHub の組織アカウントで権限管理。社内・社外で見える範囲を明確化。
2. **改版速度** — PR から本番反映まで Webhook 経由で **5分以内**。アプリの再デプロイ不要。
3. **証跡** — 全改版が PR・コミット・approvers・タイムスタンプで残る。監査要件にゼロコストで対応。
4. **品質ゲート** — GitHub Actions の lint が、人間レビューに上げる前のノイズを排除。

---

## Step 0 まとめ

- 4層アーキテクチャでドメインを純粋に保つ
- ポカヨケは domain 純関数 → テスト容易・Phase またぎで不変
- Phase 0/1/2 を同一バイナリで共存、ルーターの nest だけで段階リリース
- 認証は B 案（PIN 主軸、QR は補助）
- マニュアルは G2 案（別 GitHub repo + Webhook reload）
- マルチテナント対応の DDL を最初から
- NRT（東京）プライマリ、PG は Fly Postgres、写真は Fly Volume

---

**次の Step 1（DDL設計）に進んでよいですか？**

Phase 1 を満たし Phase 2（精算）への拡張も無理なく行える PostgreSQL DDL を、
各テーブル意図・カラム説明・インデックス・外部キー制約・監査ログ設計まで含めて出力します。
