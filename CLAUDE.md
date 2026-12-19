# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

cekernelの実証テスト用リポジトリ。Rust + [Laravel for Rust](https://laravel.com/rust)（`laravel-rust` crate）による HTMX フロントエンド付き TODO Web アプリ。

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
make test      # コンテナ内で cargo test (ARGS=... で cargo test の引数を指定可。例: make test ARGS="--test api")
make build     # コンテナ内で cargo build
make migrate   # コンテナ内でマイグレーション実行
make run       # マイグレーション実行 → サーバーをバックグラウンドで起動 (PORT=... でポート指定可)
make stop      # 実行中のサーバーを停止
make clean     # ビルド成果物を削除
make port      # サーバーのホスト側ポートを表示
make shell     # devcontainer 内でシェルを開く
make exec      # 任意コマンド実行 (例: make exec CMD="cargo clippy")
```

`make test ARGS="..."` の `ARGS` はそのまま `cargo test` に渡る。テストバイナリで絞るなら `ARGS="--test server_port"`、テスト名で絞るなら `ARGS="--test api -- test_list_empty"`。`ARGS` なしなら全テストを実行する。

`make exec CMD="..."` の `CMD` は make が展開するので、`$` は `$$` と書く。`$` 1 つだと make が変数として展開し（`$CARGO_HOME` は `$C` が空になって `ARGO_HOME` になる）、エラーにならずに結果だけが変わる。ホストのシェルにも展開させないよう、コンテナ内で展開したい部分はシングルクォートで囲む。

```bash
make exec CMD="bash -c 'ls \$\$CARGO_HOME/registry/src/*/'"
```

git worktreeで複数コンテナを同時起動可能。コンテナ名は Docker の自動生成名（例: `optimistic_hawking`）で、フォルダ名からは決まらない（`devcontainer.json` の `name` は devcontainer の表示名）。`Makefile` は label `devcontainer.local_folder`（ワークスペースの絶対パス）でコンテナを特定する。手動で探すときも同じ label を使う。

```bash
docker ps --filter "label=devcontainer.local_folder=$(pwd)"
```

## Development Process (TDD)

各ステップで必ずコミットすること。コミットメッセージ末尾に TDD ステップを示すサフィックスを付ける。

1. **RED**: テストを書く → `make test`（対象を絞るなら `make test ARGS="--test <name>"`）で失敗を確認 → コミット (`test: <説明> (RED)`)
2. **GREEN**: 最小限の実装 → `make test` でパス → コミット (`feat: <説明> (GREEN)` または `fix: <説明> (GREEN)`)
3. **REFACTOR**: リファクタ → `make check` で全チェック（fmt + lint + test） → コミット (`refactor: <説明> (REFACTOR)`)（変更がある場合）
4. **PR前**: `make ci` でCI再現確認

### Worker ライフサイクル

cekernel Worker は以下の順序で devcontainer を利用する:

```
make up → TDD サイクル (RED → GREEN → REFACTOR) → make ci → PR作成 → make down
```

## Architecture

- **Framework**: Laravel for Rust 0.3（`laravel-rust`、Axum / Tokio 上のフルスタックフレームワーク、beta）+ SQLite + Jinja view。`default-features = false` で Inertia / Vite を外しているため、アプリのビルドに Node.js は不要。`laravel` CLI も使わない（コンソールコマンドは `cargo run -- <command>`）
- **ライブラリ名**: `[lib] name = "app"`。フレームワークと `#[laravel::test]` がこの名前で import するので変えない（バイナリ名は `test-cekernel`）
- **エントリポイント**: `src/main.rs` — `app::configure().run()`。引数なしでサーバー起動、`migrate` などを渡すとコンソールコマンドを実行
- **アプリケーション構成**: `src/app.rs` — `configure()` でマイグレーションとルートを登録。ルートは `routing.routes()` で登録し、`web` / `api` グループを使わない（セッション・CSRF・`/api` プレフィックスなしのステートレス構成）
- **ルート**: `src/routes/api.rs`（REST API・`/health`）, `src/routes/web.rs`（HTMX 画面）
- **ハンドラ**: `src/http/handlers/` — `todos.rs`（REST API）, `todo_list.rs`（HTMX 画面）, `health.rs`
- **モデル**: `src/models/todo.rs` — `#[model] Todo`。`created_at` / `updated_at` は `Timestamp` で持ち、JSON では `YYYY-MM-DD HH:MM:SS` に整形する
- **エラー**: `src/errors.rs` — `AppError`（NotFound/BadRequest/Internal）, `ErrorResponse`。ハンドラは `Result<T, AppError>` を返し、`{"error": "..."}` で応答する
- **View**: `resources/views/todos/` — Jinja テンプレート（`index.html`, `item.html`）。実行時にファイルから読むので、バイナリと一緒に配置する
- **DB**: SQLite ファイル (`todos.db`)。コンテナ内でのみ存在し、gitignore済み。接続設定は `src/config/database.rs`、スキーマは `database/migrations/`。マイグレーションは `make migrate`（`make run` が先に実行する）
- **環境変数**: `.env`（gitignore済み、`dev.mk` が `.env.example` から作る）。`.env` が無いと `APP_ENV=production` 扱いになり、`APP_URL` 以外の Host へのリクエストが `400` になる。ポートは `SERVER_PORT`。プロセスの環境変数が `.env` より優先されるので、`make run PORT=...` で `.env` の値を上書きできる。ホストに公開されるのはコンテナの 3000 のみ（`appPort`）なので、3000 以外を指定するとコンテナ内からしかアクセスできない
- **サーバーログ**: `make run` はサーバーの stdout / stderr を `server.log`（gitignore済み、`dev.mk` の `SERVER_LOG` で変更可）に書く。起動のたびに上書きされる
- **トレーシング**: フレームワークが `tracing` でリクエストログ（`laravel::request`、`local` 環境では info）を出力する。ハンドラの 500 エラーは `AppError::internal` が `tracing::error!` で記録する
- **テスト**: `tests/api.rs` — インテグレーションテスト（REST API・HTMLレスポンス・エラー応答）。`tests/tracing.rs` — tracing出力検証。`tests/server_port.rs` — `SERVER_PORT` の優先順位（バイナリを起動して確認）と `make run PORT=...` の引き渡し・`make run` が呼び出し元の pipe を持ち続けないこと。`tests/makefile.rs` — `make test ARGS=...` の引き渡し（`make -n` で確認）。tracing の callsite interest はプロセス全体で共有されるため、subscriber を設定するテストは `tests/api.rs` に混ぜず別テストバイナリに置く。`tests/api.rs` / `tests/tracing.rs` は `sqlite::memory:` を使うためDBファイル不要（`src/testing.rs`）。テストごとに DB が分離されるが、auto-increment の値はテスト間で保証されないので固定の id を assert しない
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

`POST /todos` / `PATCH /todos/{id}` は `Content-Type: application/json`（`; charset=utf-8` などのパラメータ付きも可）が必要。ヘッダーが無い、または別の値の場合は `400 {"error": "..."}` を返す。

## Conventions

- TDDアプローチ: テストを `tests/api.rs` に追加してから実装
- フレームワークの API は推測せず、crate 同梱のドキュメント（コンテナ内の `$CARGO_HOME/registry/src/*/laravel-rust-<version>/docs/*.md`）を確認する。`make exec CMD=` から参照するときは `\$\$CARGO_HOME` と書く（Development Environment 参照）
- DB アクセスはモデル（`Todo::query()`, `create!`, `update!`）経由。状態の共有（`State` extractor）は不要
- REST API の JSON body は `Bytes` で受けて自前で parse する（`Request` で受けるとフレームワークが HTML の 400 を返すため）。`Content-Type` の確認も `parse_json` で行う
- テストは `#[laravel::test]` + `laravel::testing::prelude::*` の test client（`app.get(...)`, `app.post(...)`）でルーターに直接リクエストを送る（HTTPサーバー不要）。DB 障害のテストは `#[laravel::test(app = app::testing::with_unreachable_database)]`
- スキーマ変更は `database/migrations/` に新しいファイルを追加する（実行済みのマイグレーションは書き換えない）
- テストは `make test` で実行します（特定のテストだけなら `make test ARGS="--test <name>"`）
- `make run`（`make -f dev.mk run` も含む）の出力を pipe で受けない（`make run 2>&1 | tail` など）。バックグラウンドのサーバーが pipe を持ち続けると、コマンドが戻らなくなる。サーバーの出力は `server.log` を読む
- サーバーの起動確認は、`make run` と確認コマンド（`curl` など）を別の呼び出しにする。`make run; curl ...; make stop` のように 1 つのコマンドにまとめない
- ファイル編集は Edit / Write ツールで行う。Bash の heredoc・`python3` / `sed -i` などのスクリプトでファイルを書き換えない
- `Makefile` / `dev.mk` のレシピ行はタブで始まる。Edit ツールの old_string / new_string にもタブをそのまま含める
