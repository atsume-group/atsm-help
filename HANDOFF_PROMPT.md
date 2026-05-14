# 🛠 IMPLEMENTATION HANDOFF — Atsume THE HELP / Kitting OS

> **このファイルが、実装エージェントへの完全な指示書です。**
> 1ファイル単位の確認は不要。ゴール（受入基準）に到達するまで自律的に進めてください。
> 行き詰まったらこのドキュメント内の `BLOCKED?` を再読してから1回だけ人間に質問。

---

## 0. NORTH STAR — 何を作るか

**Atsume THE HELP** は、Atsume Inc. が月間 1,000 台規模で運用する IoT・エッジデバイスのキッティング業務を支える社内 OS。

**コア思想（絶対に曲げない）:**

1. **シリアルトレース** — 個体管理単位は SN（シリアルナンバー）。すべての記録は SN を主キーに積み上がる。
2. **ポカヨケ** — 28 ステップのチェックがすべて完了するまで `ship_ready` フラグは絶対に立たない。例外申請は必ず二人承認＋ログ記録。

**直近のゴール:**

- **Phase 0** を**4–6週間で本番稼働** させる（マニュアル閲覧のみ・最速で現場へ）
- 同一バイナリで **Phase 1** にシームレス拡張できるアーキテクチャを最初から組む
- DB には **Phase 2（精算管理）** を見据えた構造を仕込む（テーブルは作るが UI/API は実装しない）

---

## 1. OPERATING MODE — マルチエージェントの動かし方

### 1.1 トポロジ

```
              ┌──────────────────────────────┐
              │   PM Agent (Orchestrator)     │
              │   - 全体計画・タスク分解        │
              │   - 進捗監視・ブロッカ解消      │
              │   - DoD 到達判定              │
              └──┬──────┬──────┬──────┬──────┘
                 │      │      │      │
        ┌────────▼┐ ┌──▼──┐ ┌─▼───┐ ┌▼────────┐
        │ Backend │ │  DB │ │Front│ │ DevOps  │
        │  Agent  │ │Agent│ │Agent│ │  Agent  │
        └────┬────┘ └──┬──┘ └──┬──┘ └──┬──────┘
             │         │       │        │
             └────┬────┴───┬───┴────────┘
                  │        │
            ┌─────▼────────▼─────┐
            │     QA Agent       │  ← 各 PR・各 deliverable に必ず介入
            │   (cross-cutting)  │
            └────────────────────┘
```

### 1.2 各エージェントの責務

| エージェント | 主担当 | 副担当 |
|---|---|---|
| **PM** | 計画・進捗・DoD 判定・人間への報告 | リスク登録、決定記録 |
| **Backend** | Rust + Axum + SQLx の実装、ドメイン純粋ロジック | API テスト |
| **DB** | migrations 設計・実行、index 調整 | 監査ログ仕様 |
| **Frontend** | Askama テンプレ、htmx、`bold.css` 流用 | アクセシビリティ |
| **DevOps** | Dockerfile / fly.toml / Secrets / 監視 | デプロイランブック |
| **QA** | テスト戦略・自動化・E2E・セキュリティスキャン・コード品質 | 受入基準への適合確認 |

### 1.3 行動原則

- **ゴール駆動**：個別ステップの承認は不要。**DoD（§5）達成まで止まらない**。
- **search-first**：トークン・秘匿情報は **§7** の手順で探索してから人間に聞く。
- **失敗は素早く**：ビルド失敗・テスト失敗は10分以内に切り分け、原因を残してリトライ or 巻き戻し。
- **記録は残す**：すべての意思決定は `kitting-system/docs/decisions/NNN-*.md`（ADR形式）に追加。

---

## 2. TECH STACK — ロック済（変更不可）

| 層 | 技術 | バージョン目安 |
|---|---|---|
| 言語 | Rust | stable（rust-toolchain.toml で固定） |
| HTTP | **Axum** | 0.7 系 |
| Template | **Askama** | 0.12 系 |
| DB Driver | **SQLx** | 0.7 系（`runtime-tokio-rustls`, `postgres`, `macros`, `migrate`） |
| DB | **PostgreSQL** | 15+ |
| Log/Trace | **tracing** + `tracing-subscriber`（JSON 出力） | latest |
| Frontend | **htmx** 1.9 系 + 既存 `bold.css`（プロジェクト同梱） | — |
| Infra | **Fly.io**（HND primary, Fly Postgres） | — |
| Auth | Argon2id（PIN ハッシュ） | `argon2` crate |
| 監視 | Fly metrics + tracing → JSON logs | — |

理由を再議論しない。代替提案も不要。

---

## 3. ARCHITECTURAL DECISIONS — すべて確定済

| 決定 | 内容 |
|---|---|
| **クリーンアーキテクチャ4層** | `domain → application → infrastructure → presentation`、依存は内向き一方通行 |
| **ポカヨケ判定** | `domain::poka_yoke::is_ship_ready(unit, all_checks)` 純関数。I/O 依存ゼロ |
| **認証** | Phase 0 = **テナント共通 PIN**、Phase 1 = **ワーカー個別 PIN（Argon2id）+ QR ID プリフィル**（後付け可） |
| **マルチテナント** | 全テーブルに `tenant_id` を最初から仕込む（Phase 3 想定で DDL 不変） |
| **マニュアル本文** | **別 GitHub リポジトリ** `atsume-group/atsm-help-kitting-manuals` で管理。**起動時 git clone + Webhook で reload** |
| **マニュアル改版** | **PR レビュー（2名承認）** が承認・公開ゲート。CODEOWNERS + Branch Protection で機械的に強制 |
| **写真証拠の保管** | **Fly Volume**（DB は `sha256` と相対 path のみ） |
| **マニュアル画像** | `kitting-manuals` リポ同梱（PR で一緒に改版） |
| **リージョン** | **HND** primary。Phase 2 で NRT 増設余地 |
| **DDL/migrations** | `sqlx-cli` migrations。Phase 1 用と Phase 2 用を別ファイルで |
| **session** | Cookie（HttpOnly, SameSite=Lax, Secure）+ サーバ側保管 |
| **Time** | `domain::Clock` trait、`SystemClock` を infra で。テストでは `FixedClock` |

詳細根拠は `kitting-system/docs/00-architecture.md` を **必ず読んでから着手**。

---

## 4. SOURCE MATERIALS — 既に確定しているもの

実装エージェントは以下を **絶対の真実** として扱うこと。質問しない。

| ファイル | 役割 |
|---|---|
| `kitting-system/docs/00-architecture.md` | アーキ全体・ディレクトリ構成・ルーティング戦略・PR レビュー運用 |
| `Index.html` | 企画説明ページ。**roadmap / KPI / リスクレジスタ / 着手14日計画** がそのまま受入基準 |
| `Manual.html` + `manual-views.js` | KIT-A1 マニュアル UI のデザイン原典。Phase 0 の Askama テンプレに移植する |
| `Production.html` | Phase 1 完了後の管理者ダッシュボード UI 原典 |
| `bold.css` + `portal.css` | デザインシステム CSS。**そのまま** `static/` に配置 |
| `theme.js` | テーマ切替スクリプト |
| `manual-views.js` | 28 ステップのデータ＋ 3 レイアウト切替ロジック。**データ構造を Rust 側 manifest.toml に対応付ける** |

**実装方針:**
- `manual-views.js` の `STEPS` / `PHASES` データ構造を、Rust 側の `Manifest` / `Step` 構造体と 1:1 対応させる
- 3 レイアウト切替（A/B/C）は **Phase 0 でも提供必須**。Askama 内で動的切替（JS は `manual-views.js` を流用）

---

## 5. ACCEPTANCE CRITERIA — DoD（これに到達したら完了）

### 5.1 Phase 0（必須・本番稼働可能）

- [ ] テナント共通 PIN ゲートで認証できる
- [ ] `/m/:kit/:version` でマニュアルを閲覧できる
- [ ] **3レイアウト切替**（Step-by-step / Article / Quick Reference）が動く
- [ ] マニュアル本文は `atsume-group/atsm-help-kitting-manuals` リポからの起動時 git clone で取得
- [ ] GitHub Webhook（HMAC-SHA256 検証）で `git pull` + reload が動く
- [ ] `manifest.toml` を Rust でパースして表示できる（28ステップが既存ポータルと同じ内容で表示される）
- [ ] 全画面が `bold.css` + `portal.css` の既存デザインで描画される
- [ ] `tracing` で構造化ログが出ている
- [ ] Dockerfile（マルチステージ）でイメージサイズ < 80MB（distroless 推奨）
- [ ] `fly.toml` で Fly Machine 起動、ヘルスチェック緑
- [ ] `/healthz` `/readyz` エンドポイント実装
- [ ] **HND リージョン**で稼働
- [ ] Fly Postgres 接続（Phase 0 では使わなくても **conn pool は確立**）
- [ ] Secrets は `fly secrets` で投入（コミット禁止）

### 5.2 Phase 1（スキャフォルディングのみ）

- [ ] `presentation/phase1/` ディレクトリと **ルーター骨格**が存在（実装は最小）
- [ ] `application/record_check.rs` の **trait と signature** が定義済
- [ ] `domain::poka_yoke::is_ship_ready()` の **コアロジック実装＋単体テスト**（27/28 では false、28/28 で true、SN 不一致で error）
- [ ] migrations `0001_phase1_core.sql` が **完全な DDL** として存在
- [ ] htmx の `_step_row.html` partial と `step_check.rs` ハンドラの **骨格＋"not implemented yet" レスポンス**

### 5.3 Phase 2（DB のみ）

- [ ] migrations `0003_phase2_settlement.sql` が **テーブル定義のみ** 存在（API なし、UI なし）
- [ ] `domain::settlement.rs` に **構造体スケルトン**（Price, Coefficient, Invoice の field 定義のみ）

### 5.4 横断必須

- [ ] **テストカバレッジ**: domain 層 90%以上、application 層 70%以上
- [ ] **`cargo clippy -- -D warnings`** で警告 0
- [ ] **`cargo fmt --check`** がクリーン
- [ ] **`cargo audit`** で High/Critical 0
- [ ] **CI**: GitHub Actions で push 時に上記すべて実行
- [ ] **README.md**: ローカル開発手順・テスト実行・デプロイ手順
- [ ] **runbook**: `docs/runbook.md`（障害対応・ロールバック手順）

---

## 6. QA — テスト戦略（QA Agent が責任を持つ）

### 6.1 必須テスト

| 層 | 種別 | 範囲 |
|---|---|---|
| **domain** | `#[test]` 単体テスト | 全 pub 関数、特に `poka_yoke::is_ship_ready` の境界条件 |
| **application** | `sqlx::test` 結合テスト | 全ユースケース、in-memory or test container Postgres |
| **infrastructure** | `sqlx::test` | Repository 実装の往復確認（write→read） |
| **presentation** | `axum::Router::oneshot` テスト | 主要エンドポイントの HTTP ステータス・ヘッダ・レスポンス本文 |
| **E2E** | `playwright` または `cargo test` で実バイナリ起動 | PIN ログイン→マニュアル閲覧→3レイアウト切替 |
| **負荷** | `wrk` or `bombardier` で 100 req/s ×10秒 | Phase 0 のマニュアル閲覧で p99 < 500ms |
| **セキュリティ** | `cargo audit`, `cargo deny`, `trivy` for Docker image | High/Critical 0 |

### 6.2 ポカヨケのテストは「絶対に通す」

`domain::poka_yoke::is_ship_ready` の `#[test]` を **少なくとも10ケース** 用意。

```rust
#[test]
fn ship_ready_blocked_when_27_of_28() { ... }      // false
#[test]
fn ship_ready_true_when_all_28() { ... }            // true
#[test]
fn ship_ready_rejects_duplicate_check() { ... }     // error
#[test]
fn ship_ready_rejects_check_for_wrong_sn() { ... }  // error
#[test]
fn ship_ready_rejects_check_before_unit_started() { ... }
#[test]
fn ship_ready_records_evidence_sha256() { ... }
// ...etc
```

カバレッジは **branch coverage** で測る（`cargo-llvm-cov`）。

### 6.3 セキュリティ要件

- 認証クッキーは `HttpOnly; Secure; SameSite=Lax`
- PIN は **必ず Argon2id**（パラメータは OWASP 推奨：m=19MiB, t=2, p=1 以上）
- ログイン失敗 5 回で **15分ロックアウト**（IP + ワーカーID で集計）
- IP キー（デバイス固有キー）は **絶対にワーカー画面に表示しない**
- すべての `request_id` を `tracing` に乗せ、エラー時に grep 可能にする
- HTML エスケープは Askama の autoescape を使う。`{{ raw_html|safe }}` の使用は理由を ADR に記録
- GitHub Webhook 受信時は **`X-Hub-Signature-256` を HMAC-SHA256 で必ず検証**（一致しなければ 401）

---

## 7. CREDENTIALS & SECRETS — search-first、なければ聞く

### 7.1 探索手順（必須）

実装エージェントが必要とする可能性が高い秘匿情報：

| 必要な情報 | 環境変数名 | 探索場所（優先順） |
|---|---|---|
| GitHub PAT（Webhook 設定 + clone 用） | `GITHUB_TOKEN` | (1) 同プロジェクトの `.env` (2) 他プロジェクトの過去会話・`.env` (3) `~/.config/` (4) GH App 連携 |
| GitHub Webhook secret | `WEBHOOK_SECRET` | (1) 自前生成（32バイト乱数）でOK・ユーザに共有 |
| Fly.io API token | `FLY_API_TOKEN` | (1) 同プロジェクト (2) 他プロジェクトの fly.toml 周辺 (3) `~/.fly/config.yml` |
| Postgres URL（Fly Postgres） | `DATABASE_URL` | (1) `fly postgres create` で発行されたものを `fly secrets` 経由で取得 (2) ローカル開発は `postgres://postgres:postgres@localhost:5432/help_dev` |
| Cookie 署名鍵 | `COOKIE_KEY` | 自前生成（64バイト乱数）→ `fly secrets set` |
| Argon2 ペッパー（任意） | `PIN_PEPPER` | 自前生成（32バイト乱数）→ `fly secrets set` |
| tenant 初期 PIN | `INITIAL_TENANT_PIN` | 人間が指定（**聞く**） |

### 7.2 探索コマンド例（参考）

```bash
# 同プロジェクト内
grep -r "FLY_API_TOKEN\|GITHUB_TOKEN\|DATABASE_URL" . --include="*.env*" --include="*.toml" 2>/dev/null

# 他プロジェクト（read-only access があれば）
# → クロスプロジェクトのファイル参照機能を活用

# 過去の会話履歴（システムが許す範囲で）
# → 「fly token」「github pat」「webhook secret」などで検索
```

### 7.3 ユーザに聞く前のチェックリスト

1. このプロジェクトの `.env*` `*.toml` `docs/` を確認した？
2. 他プロジェクト（特に Atsume 配下のもの）の同名ファイルを確認した？
3. ローカルの `~/.fly/` `~/.config/gh/` を確認した？
4. それでも見つからなければ **まとめて1回だけ** 人間に問い合わせる。1個ずつ聞かない。

---

## 8. WORK LOOP — PM が動かすサイクル

```
[PM] 計画立案 → タスク分解 → ADR 起票
  │
  ▼
[Worker × N] 並列実装（Backend / DB / Frontend / DevOps）
  │
  ▼
[QA] レビュー
  ├─ コード品質: clippy / fmt / audit
  ├─ テスト: unit / integration / e2e
  ├─ セキュリティ: §6.3 全項目
  └─ デザイン整合: 既存 portal HTML との見た目一致を screenshot で確認
  │
  ▼
[QA → PM] PASS / NEEDS_WORK
  │
  ▼
[PM] DoD §5 のチェックリスト更新
  │
  ▼
[PM] DoD 100% ? → YES: 完了報告 / NO: ループ継続
```

### 8.1 一回のサイクルの上限

- **タスク粒度**：1ファイル〜数ファイル、1〜3時間で終わる単位
- **PR 粒度**：1 PR = 1 論理変更。merge 前に必ず QA Agent が approve
- **CI**：すべての PR で `cargo test --all`, `clippy -D warnings`, `fmt --check`, `audit`

### 8.2 BLOCKED? — どうしても進めない時の挙動

1. 30 分以上停滞 → PM が再計画
2. それでも進めない → 人間に **問題・試した対処・必要な情報** を1つの整理されたメッセージで通知
3. **絶対にやらない**：依存ライブラリの勝手な追加、要件の勝手な縮小、テストの skip

---

## 9. DELIVERABLES — 完了時に存在すべきもの

```
kitting-system/
├── Cargo.toml                          ★ workspace 化していなくても OK
├── Cargo.lock                          ★ コミット必須
├── rust-toolchain.toml                 ★ stable pin
├── .env.example                        ★ すべての ENV を列挙
├── .dockerignore
├── Dockerfile                          ★ multi-stage, distroless, < 80MB
├── fly.toml                            ★ HND, machines, healthcheck
├── README.md                           ★ ローカル開発・テスト・デプロイ
│
├── src/                                ★ §3 の構成に従う（domain/application/infrastructure/presentation）
│
├── migrations/
│   ├── 0001_phase1_core.sql            ★ 完全な DDL（Phase 1 用）
│   ├── 0002_audit_log.sql              ★ 10年保持の監査
│   └── 0003_phase2_settlement.sql      ★ テーブルだけ
│
├── static/
│   ├── bold.css                        ★ プロジェクトルートからコピー
│   ├── portal.css                      ★ 同上
│   ├── theme.js                        ★ 同上
│   ├── manual-views.js                 ★ 同上（または書き換え相当を Rust ↔ Askama 連携）
│   └── htmx.min.js                     ★ vendored、CDN 依存しない
│
├── tests/
│   ├── poka_yoke_integration.rs        ★ ポカヨケ結合テスト
│   ├── phase0_view.rs                  ★ Phase 0 E2E
│   └── webhook_signature.rs            ★ GitHub Webhook HMAC 検証
│
├── docs/
│   ├── 00-architecture.md              ★ 既存
│   ├── runbook.md                      ★ 障害対応・ロールバック・Fly コマンド
│   ├── manual-repo-setup.md            ★ kitting-manuals リポの作り方
│   └── decisions/                      ★ ADR ディレクトリ
│       ├── 001-clean-architecture.md
│       ├── 002-pin-and-qr-auth.md
│       ├── 003-github-pr-for-manuals.md
│       └── ...
│
└── .github/
    └── workflows/
        ├── ci.yml                      ★ test + clippy + fmt + audit
        └── deploy.yml                  ★ main merge で Fly へ自動デプロイ
```

別途、姉妹リポジトリ：

```
atsume-group/atsm-help-kitting-manuals/                 ★ 別 GitHub repo
├── kits/
│   └── kit-a1/
│       ├── manifest.toml               ★ 28ステップ・写真メタ
│       ├── images/                     ★ 写真本体（プレースホルダで OK、後で差し替え）
│       └── docs/safety.md
├── .github/
│   ├── CODEOWNERS                      ★ ops-lead + quality-lead を必須レビュア
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/
│       └── manifest-lint.yml           ★ TOML 構文・ステップ番号連続性・画像参照整合
└── README.md
```

---

## 10. STYLE GUIDE

### 10.1 Rust コーディング

- `#[must_use]` を返す `Result` には適切に annotate
- `unwrap()` / `expect()` は **テストコード以外で禁止**。`?` か `anyhow::Context` を使う
- エラー型は `thiserror` で domain ごとに定義。`presentation` 層で `IntoResponse` 実装
- ログは `tracing::info_span!` で関連 ID を必ず付ける
- `tracing::error!` を出したら、HTTP レスポンスにユーザ向けの安全なメッセージを返す（内部詳細は出さない）

### 10.2 SQL

- スネークケース、複数形テーブル名（`units`, `unit_progress`）
- すべてのテーブルに `tenant_id UUID NOT NULL`
- すべての行に `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`, `updated_at` トリガで自動更新
- 監査対象テーブルは `audit_events` への INSERT トリガ
- インデックスは `WHERE` 句で使う列に必ず付ける（特に `(tenant_id, sn)`、`(tenant_id, status, updated_at)` など）

### 10.3 HTML / Askama

- すべて `{% extends "_layout.html" %}` を継承
- htmx 属性は `hx-` 接頭辞のみ。生 JS は避け、必要なら `manual-views.js` のように分離
- アクセシビリティ：`<label>` / `aria-*` / フォーカス outline を消さない

---

## 11. NON-NEGOTIABLES（絶対に違反しない）

1. **ポカヨケ判定をスキップする抜け道を作らない**（即時 reject の test 必須）
2. **PIN をログ・エラー・URL に出さない**
3. **IP キーをワーカー画面に表示しない**
4. **マニュアル本文を main リポにコミットしない**（必ず `kitting-manuals` 経由）
5. **PR を経由しないマージはしない**（CODEOWNERS と Branch Protection で機械的に防ぐ）
6. **`unsafe` Rust は使わない**
7. **CI を緑にしないままデプロイしない**

---

## 12. ORIGINAL ENGINEERING SPEC — 参照用

実装エージェントの参照用に、元の Step 0..4 を引用：

> ## Step 0: ディレクトリ構成とアーキテクチャの合意
> Rust のディレクトリツリー（CA / DDD 意識）と、Phase 0 / Phase 1 ルーティング戦略を示す。
>
> ## Step 1: 拡張性を担保するデータベース設計
> Phase 1 を満たし Phase 2 へ拡張可能な PostgreSQL DDL。各テーブル意図・インデックス・FK 制約。
>
> ## Step 2: Rust バックエンドのコア実装
> Cargo.toml 依存、Axum ルーティング、ポカヨケのコアロジックと単体テスト。
>
> ## Step 3: htmx フロントエンド
> Askama テンプレで Phase 0 / Phase 1 の HTML。htmx で非同期チェック更新。
>
> ## Step 4: Fly.io 本番デプロイ
> マルチステージ Dockerfile、fly.toml、Fly Postgres、Secrets、ターミナルコマンド。

**ただし元の指示「1ステップずつ止まる」は適用しない。** これは多人数エージェントの並列実装を前提にしたため、PM がスケジューリングする。

---

## 13. COMPLETION REPORT — 終わったら出す形式

実装完了時、PM Agent は以下を1つの Markdown でユーザに提出：

```markdown
# 完了報告 — Atsume THE HELP / Phase 0

## DoD チェックリスト
- [x] §5.1 すべて
- [x] §5.2 すべて
- [x] §5.3 すべて
- [x] §5.4 すべて

## デプロイ URL
https://help.atsume.io  (Fly App: help-atsume)

## テスト結果
- domain coverage: 94.2%
- application coverage: 81.5%
- E2E: 14 / 14 pass
- 負荷: p99 = 312ms @ 100 req/s

## 既知の制限
- ...

## 次のアクション（人間がやること）
1. kitting-manuals リポの CODEOWNERS に実在のユーザを登録
2. テナント PIN を本番値に変更（現在は INITIAL_TENANT_PIN）
3. ...
```

---

## 14. 質問しないで OK な事項（DECIDED.md と同義）

以下は **既に決まっている**。再質問しないこと：

- ✅ 言語：Rust
- ✅ Web フレームワーク：Axum
- ✅ テンプレート：Askama
- ✅ DB：PostgreSQL
- ✅ Infra：Fly.io
- ✅ デザイン：BOLD（`bold.css` + `portal.css` をそのまま使う）
- ✅ ブランド名：Atsume THE HELP
- ✅ 認証：PIN + QR（PIN 先行）
- ✅ マニュアル：別 GitHub repo + PR レビュー + Webhook reload
- ✅ マルチテナント：最初から `tenant_id` 込み
- ✅ リージョン：HND primary

---

## 15. KICK-OFF — エージェントへの最初の一言

> **「§5 の DoD すべてに ✅ がつくまで、止まらずに進めてください。 §7 で秘匿情報を探索した結果、必要なものが見つからなければ、まとめて1回だけ人間に聞いてください。§0 の North Star、§3 の Architectural Decisions、§4 の Source Materials を必ず最初に読み込むこと。実装は§9 のディレクトリ構成に従う。終わったら §13 のフォーマットで報告。」**

以上。
