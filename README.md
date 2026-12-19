# test-cekernel

[cekernel](https://github.com/clonable-eden/cekernel) の実証テスト用リポジトリ。Rust + [Laravel for Rust](https://laravel.com/rust) による HTMX フロントエンド付き TODO Web アプリ。

## Setup

ホストに Node.js 24 LTS + pnpm が必要（devcontainer CLI 用）。Rust はコンテナ内に閉じ込める。

```bash
make setup   # pnpm install (devcontainer CLI)
make up      # devcontainer 起動
make run     # マイグレーション実行 → サーバー起動 (PORT=... でポート指定可)
make port    # サーバーのホスト側ポートを表示
```

`make run` は `.env` が無ければ `.env.example` から作る。`.env` が無いまま起動すると `APP_ENV=production` 扱いになり、`APP_URL` 以外の Host へのリクエストが `400` になる。

`make run PORT=4000` のように指定したポートは `.env` の `SERVER_PORT` より優先される。ホストに公開されるのはコンテナの 3000 のみなので、3000 以外はコンテナ内（`make shell`）からアクセスする。

devcontainer の起動に失敗したときは、まず `make down` で削除してから `make up` で起動し直す。

## Make Targets

全ターゲットの一覧は `make help` で確認できる。

- `make help` で target の一覧を確認できます

## API

### HTML/HTMX エンドポイント

| Method | Path | Description |
|--------|------|-------------|
| GET | / | TODO 一覧ページ（HTMX フロントエンド） |
| POST | / | TODO 作成（フォーム送信、HTMX） |
| POST | /todos/{id}/toggle | 完了状態トグル（HTMX） |
| POST | /todos/{id}/delete | 削除（HTMX） |

### REST API エンドポイント

| Method | Path | Description |
|--------|------|-------------|
| GET | /health | ヘルスチェック (`{"status":"ok"}` or `503 {"status":"unhealthy","error":"..."}`) |
| GET | /todos | 一覧取得 |
| POST | /todos | 作成 (`{"title": "...", "content": "..."}`) |
| PATCH | /todos/{id} | 更新 (`{"title": "...", "content": "...", "completed": true}`) |
| DELETE | /todos/{id} | 削除 |

`POST /todos` / `PATCH /todos/{id}` は `Content-Type: application/json`（`; charset=utf-8` などのパラメータ付きも可）が必要。ヘッダーが無い、または別の値の場合は `400 {"error": "..."}` を返す。

## Development

TDD アプローチで開発する。

1. **RED**: テストを書く → `make test` で失敗を確認（`make test ARGS="--test api"` のように `cargo test` の引数を渡して対象を絞れる）
2. **GREEN**: 最小限の実装 → `make test` でパス
3. **REFACTOR**: リファクタ → `make check` で全チェック
4. **PR前**: `make ci` で CI 再現確認

- コンソールコマンドは `cargo run -- <command>` で実行できます

## Project Structure

```
src/
  main.rs               — エントリポイント（引数なしでサーバー起動、`migrate` 等でコンソールコマンド）
  lib.rs                — モジュール宣言
  app.rs                — アプリケーション構成（マイグレーション・ルート登録）
  testing.rs            — テスト用アプリケーション（`#[laravel::test]` が使う）
  errors.rs             — エラー型 (AppError, ErrorResponse)
  config/database.rs    — DB 接続設定（既定は SQLite `todos.db`）
  models/todo.rs        — Todo モデル
  routes/api.rs         — REST API と /health のルート
  routes/web.rs         — HTMX 画面のルート
  http/handlers/
    todos.rs            — REST API ハンドラ
    todo_list.rs        — HTMX 画面ハンドラ
    health.rs           — ヘルスチェック
database/migrations/    — マイグレーション
resources/views/todos/
  index.html            — メインページ（`todos` ブロックをリストの fragment として返す）
  item.html             — TODO アイテム部分 view
tests/
  api.rs                — インテグレーションテスト（REST API・HTML・エラー応答）
  tracing.rs            — tracing 出力検証（subscriber を設定するため別テストバイナリ）
  server_port.rs        — SERVER_PORT の優先順位・make run PORT=... の引き渡し・make run の出力切り離し検証
  makefile.rs           — make test ARGS=... の引き渡し検証
.env.example            — 開発用の環境変数（`.env` の雛形）
dev.mk                  — 開発用 Makefile インクルード
renovate.json           — Renovate 設定（依存自動更新）
rust-toolchain.toml     — Rust ツールチェーン指定
```

> このリポジトリは cekernel の検証にも使われています。

## License

Licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
