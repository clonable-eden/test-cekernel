# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

cekernelの実証テスト用リポジトリ。Rust + Axum による HTMX フロントエンド付き TODO Web アプリ。

## Development Environment

すべての開発はdevcontainer内で行う。ホストには Node.js 24 LTS + pnpm が必要（devcontainer CLI 用）。Rustはコンテナ内に閉じ込める。

```bash
make help      # ターゲット一覧を表示
make setup     # ホスト側: pnpm install (devcontainer CLI)
make up        # devcontainer 起動（起動済みならスキップ）
make down      # devcontainer 停止・削除
make rebuild   # devcontainer を再ビルドして起動
make fmt       # コード整形 (cargo fmt)
make lint      # clippy チェック
make check     # fmt → lint → test 一括実行
make ci        # CI 再現 (fmt --check → clippy → test → build --release)
make test      # コンテナ内で cargo test
make build     # コンテナ内で cargo build
make run       # サーバーをバックグラウンドで起動
make stop      # 実行中のサーバーを停止
make clean     # ビルド成果物を削除
make port      # サーバーのホスト側ポートを表示
make shell     # devcontainer 内でシェルを開く
make exec      # 任意コマンド実行 (例: make exec CMD="cargo clippy")
```

git worktreeで複数コンテナを同時起動可能。コンテナ名は `cekernel-<フォルダ名>` で一意になる。

## Development Process (TDD)

各ステップで必ずコミットすること。コミットメッセージ末尾に TDD ステップを示すサフィックスを付ける。

1. **RED**: テストを書く → `make test` で失敗を確認 → コミット (`test: <説明> (RED)`)
2. **GREEN**: 最小限の実装 → `make test` でパス → コミット (`feat: <説明> (GREEN)` または `fix: <説明> (GREEN)`)
3. **REFACTOR**: リファクタ → `make check` で全チェック（fmt + lint + test） → コミット (`refactor: <説明> (REFACTOR)`)（変更がある場合）
4. **PR前**: `make ci` でCI再現確認

### Worker ライフサイクル

cekernel Worker は以下の順序で devcontainer を利用する:

```
make up → TDD サイクル (RED → GREEN → REFACTOR) → make ci → PR作成 → make down
```

## Architecture

- **Framework**: Axum 0.8（軽量Web）+ SQLite（sqlx async）+ Askama（テンプレート）
- **エントリポイント**: `src/main.rs` — DB接続・サーバー起動・tracing初期化（`PORT` 環境変数でポート指定可）
- **ルーター・DB初期化**: `src/lib.rs` — `app()`, `setup_db()`, re-exports
- **モデル**: `src/models.rs` — `Todo`, `CreateTodo`, `UpdateTodo`, `CreateTodoForm`
- **ハンドラ**: `src/handlers.rs` — REST API + HTMX ハンドラ
- **エラー**: `src/errors.rs` — `AppError`（NotFound/BadRequest/Internal）, `ErrorResponse`
- **テンプレート**: `templates/` — Askama テンプレート（`index.html`, `todo_item.html`, `todo_list.html`）
- **DB**: SQLite ファイル (`todos.db`)。コンテナ内でのみ存在し、gitignore済み。マイグレーションは `setup_db()` でアプリ起動時に実行
- **トレーシング**: `tracing` + `tower-http` TraceLayer でリクエストログを出力
- **テスト**: `tests/api.rs` — インテグレーションテスト（REST API・HTMLレスポンス・エラー応答）。`tests/tracing.rs` — tracing出力検証。tracing の callsite interest はプロセス全体で共有されるため、subscriber を設定するテストは `tests/api.rs` に混ぜず別テストバイナリに置く。いずれも `sqlite::memory:` を使うためDBファイル不要
- **CI**: GitHub Actions（`ci.yml`）— path-filtering（`changes` ジョブ）→ fmt → clippy → test → build → `cargo-audit`（`gate` ジョブで集約）。`verify-lockfile.yml` が `gh actions-lock --verify` で `actions.lock` を検証する
- **Actions lockfile**: `.github/workflows/actions.lock` に全 action の commit を固定（`uses:` はタグ参照）。`uses:` を変更したら `gh actions-lock` で再生成し一緒にコミットする。Renovate は action 更新時に lockfile を自動再生成する。`verify-lockfile.yml` の `gh-actions-lock` extension バージョン（`--pin`）は `renovate.json` の regex custom manager で追従し、automerge 対象外（手動確認してマージ）

## API Endpoints

### HTML/HTMX

| Method | Path | Description |
|--------|------|-------------|
| GET | / | TODO 一覧ページ（HTMX フロントエンド） |
| POST | / | TODO 作成（フォーム送信、HTMX） |
| POST | /todos/{id}/toggle | 完了状態トグル（HTMX） |
| POST | /todos/{id}/delete | 削除（HTMX） |

### REST API

| Method | Path | Description |
|--------|------|-------------|
| GET | /health | ヘルスチェック (`{"status":"ok"}` or `503 {"status":"unhealthy","error":"..."}`) |
| GET | /todos | 一覧取得 |
| POST | /todos | 作成 (`{"title": "...", "content": "..."}`) |
| PATCH | /todos/{id} | 更新 (`{"title": "...", "content": "...", "completed": true}`) |
| DELETE | /todos/{id} | 削除 |

## Conventions

- TDDアプローチ: テストを `tests/api.rs` に追加してから実装
- 状態管理は `Arc<SqlitePool>` を Axum の `State` extractor で共有
- テストは `tower::ServiceExt::oneshot` でルーターに直接リクエストを送る（HTTPサーバー不要）
- 依存: `askama`（テンプレート）, `tracing` / `tracing-subscriber`（構造化ログ）, `tower-http`（TraceLayer, ServeDir）
