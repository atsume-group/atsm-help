# atsm-help

Atsume THE HELP / Kitting OS — 株式会社アツメの IoT / エッジデバイス kitting ライン
(月産 ~1,000 台) 向け、シリアル追跡 + poka-yoke の作業フローシステム。GitHub org `atsume-group`。

## ミッション
SN (シリアル番号) を管理単位に、全 28 件の KIT-A1 ステップチェックが揃うまで
`ship_ready` を立てない poka-yoke で、出荷品質を機構的に担保する。

## 構成
- 単一 Rust バイナリ (`atsm-help`)。4 層クリーンアーキ、依存は内向きのみ:
  `domain ← application ← infrastructure ← presentation`。
- `src/domain/` — 純粋な値オブジェクト + `poka_yoke::is_ship_ready`。I/O なし。
- `src/application/` — ユースケース、ポート (trait) 定義。
- `src/infrastructure/` — Postgres repo、auth (Argon2id PIN / QR / session)、
  `content/git_loader` (マニュアル git ローダ + webhook hot-reload)、photo_store。
- `src/presentation/` — Axum router、Askama テンプレート、middleware。
  phase0 (マニュアル閲覧 + tenant PIN gate) / phase1 (worker PIN + QR + 進捗記録) /
  admin (生産管理ダッシュボード)。
- マニュアル本体は別 repo [`atsm-help-kitting-manuals`](https://github.com/atsume-group/atsm-help-kitting-manuals)。
  起動時に clone し webhook で hot-reload。ローカルは sibling checkout を参照
  (`MANUAL_SOURCE=local`, `../../kitting-manuals`)。
- スタック: Axum 0.7 / Askama 0.12 / SQLx 0.8 (postgres, macros 不使用) /
  PostgreSQL 15+ / htmx 1.9 / tracing(JSON) / Fly.io (nrt)。

## 開発
```bash
cp .env.example .env                 # COOKIE_KEY / PIN_PEPPER は dev では空可
docker run --name help-pg -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=help_dev -p 5432:5432 -d postgres:15
sqlx migrate run                     # migrations/0001..0003
cargo run                            # http://0.0.0.0:8080
cargo test --all
```
QA ゲート (CI 必須通過): `cargo fmt --check` / `cargo clippy -- -D warnings` /
`cargo test --all` / `cargo audit`。カバレッジ目標 domain ≥ 90% / application ≥ 70%。
詳細仕様 `docs/00-architecture.md`、決定記録 `docs/decisions/`。

## デプロイ
Fly.io `nrt` (東京) リージョン、app 名 `atsm-help`、Managed Postgres。
`fly deploy`。secret は `fly secrets set` で注入しコミットしない
(COOKIE_KEY / PIN_PEPPER / WEBHOOK_SECRET / INITIAL_TENANT_PIN / MANUAL_GIT_URL)。
`DATABASE_URL` は `fly mpg attach` が自動設定。`/data` 永続ボリュームに
manuals clone + photo evidence。手順全般は `docs/runbook.md`。

## 残タスク/状態
- Phase 0 (マニュアル閲覧 3 レイアウト + tenant PIN gate) = production target。
- Phase 1 (worker PIN + QR + poka-yoke 進捗記録) = scaffolding。
- Phase 2 (精算 / 請求) = DB テーブルのみ (`migrations/0003`)。
- 直近は landing / onboarding ツアー、生産管理ダッシュボード、作業者画面 demo を実装。

## gotcha
- SQLx は **0.8** へ上げ済み (RUSTSEC-2024-0363 回避)。`macros` feature は意図的に不使用
  (runtime-checked `sqlx::query()` を使う。`query!` を足さない)。経緯 `docs/decisions/006-`。
- poka-yoke の不備例外は 2 名承認 + audit log 必須。`ship_ready` を直接いじらない。
- `panic = "abort"` (release)。tenant/worker PIN リテラルはコミット禁止
  (過去に commit から除去済み)。

<!-- atsume-log-analysis -->
## ログ解析（サービス改善用）
アクセスログは共通基盤 `atsume-access-log`(Cloudflare Analytics Engine / dataset `atsume_access_log` / index1=`atsm-help`) に集約。

改善ループ:
- `./analyze-logs` を実行 → ステータス分布・エラーパス(4xx/5xx)・遅延(p95)・流入元・**改善のヒント** を Markdown で取得し、それを読んで直す。
- `./analyze-logs --since 30`(期間)、`--format json`(機械処理)。
- 全サービス横断: `node /Users/kentarohawata/work/dev/10-product/atsume-access-log/analyze.mjs --all`。週次 digest は金曜にメール/Slack 配信。

ログ0件なら ingest 未接続。`atsume-access-log/clients/` の雛形を組込み `rollout.sh` で `ACCESS_LOG_INGEST_URL/TOKEN` を配布→デプロイすると解析が機能する。
<!-- /atsume-log-analysis -->
