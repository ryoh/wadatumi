# 依存レビュー記録

依存（crate・開発ツール）を追加するたびに、必要性・ライセンス・保守状況・脆弱性・実行リスク（build.rs、proc macro、ネイティブライブラリ）を記録する。版の更新はユーザー承認を要する。

## 開発ツール（配布物に含めない）
| ツール | 版 | 固定方法 | 必要性 | ライセンス | 保守状況（2026-12-03） | 脆弱性 | 実行リスク | 承認 |
|---|---|---|---|---|---|---|---|---|
| Rust toolchain | 1.100.1 | rust-toolchain.toml | ビルド | MIT OR Apache-2.0 | 公式stable（2026-11-25） | — | — | 2026-12-03 回答Q10 |
| cargo-deny | 0.22.2 | mise.toml / mise.lock（チェックサム） | ライセンス・脆弱性・依存方向・取得元の検査 | MIT OR Apache-2.0 | 公開GitHubリリースの最新版 | 既知なし | 公式リリースのビルド済みバイナリ | 段階A承認（2026-12-03） |
| cargo-audit | 0.23.0 | mise.toml / mise.lock（チェックサム） | RustSec脆弱性検査 | MIT OR Apache-2.0 | 公開GitHubリリースの最新版 | 既知なし | 公式リリースのビルド済みバイナリ | 段階A承認（2026-12-03） |

## 製品crate
段階A時点では外部crate依存なし。段階B以降、追加ごとにこの表へ追記する。

| crate | 版 | 使用crate | 必要性 | ライセンス | 保守状況 | 脆弱性 | build.rs / proc macro / native | 承認 |
|---|---|---|---|---|---|---|---|---|
| gpui-kit | =0.12.0（features: gpui-pre, component, assets, x11。default-features無効） | wadatumi-app のみ（deny.toml bansで強制） | GUI（ADR 0002） | Apache-2.0 | 2026-11-30公開、活発（ただし破壊的変更が頻繁なため完全固定） | advisories：段階B内で確認（サンドボックス外実行） | 推移依存807（全OS分）。build.rs・proc macro多数、macOSでcbindgen、Windowsでは MSVC・CMake 必須 | 段階B承認（2026-12-03） |

### gpui-kit 推移依存で許可外だったライセンス（2026-12-03 承認済み）
| ライセンス | crate | 経路 | 配布物への含有 | 扱い |
|---|---|---|---|---|
| MPL-2.0 | cbindgen | gpui-pre-apple の build-dependency | なし（macOS/iOSビルド時のみ） | 個別例外 |
| MPL-2.0 | dwrote | zed-font-kit 経由 | 可能性あり（実ビルドで確認） | 個別例外 |
| MPL-2.0 | option-ext | dirs-sys 経由（Linux/macOSのフォント、rust-embedのproc macro） | あり（Linux/macOS） | 個別例外 |
| 0BSD | enum-iterator, enum-iterator-derive | gpui-component | あり | 許可一覧へ追加 |
| CC0-1.0 | notify | gpui-component | あり（全OS） | 許可一覧へ追加 |
| CC0-1.0 | tiny-keccak | Linux xim 経由の proc macro | なし（ビルド時のみ） | 許可一覧へ追加 |
| BSL-1.0 | xxhash-rust | notify 経由 | あり | 許可一覧へ追加 |
