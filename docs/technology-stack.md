# 技術選定一覧
すべて採用候補。バージョン・実ビルド・ライセンスはPoCで記録。

| 領域 | 第一候補 | 注意 |
|---|---|---|
| GUI | GPUI Kit / GPUI | 公式 https://gpui-kit.com/ 、IME・D&D・仮想化 |
| async | tokio, tokio-util | UI連携 |
| FTP/FTPS | suppaftp, rustls | Implicit非推奨APIの代替調査、REST・文字コード |
| SFTP | russh, russh-sftp | ssh2を代替候補、鍵形式・ホスト検証 |
| 永続化 | serde, toml, rusqlite | SQLite同梱と移行 |
| 比較 | blake3, sha2, similar | SHA1/MD5は旧サーバー互換のみ |
| ファイル | ignore, globset, walkdir, notify, filetime, encoding_rs, image, infer, tempfile | 必要なものだけ |
| 安全性 | keyring, argon2, aes-gcm, zeroize, secrecy, getrandom, rustls-native-certs | OSバックエンドと乱数 |
| OS | directories, windows, rustix, rfd, open, notify-rust | GPUI標準優先 |
| 共通 | tracing, tracing-subscriber, tracing-appender, thiserror, anyhow, rust-i18n, uuid, jiff | 必要性確認。日時はjiff（chronoはRUSTSEC-2026-0543で保守終了のため不採用、2026-12-03） |
| テスト | proptest, criterion, testcontainers | Dockerと実機 |

secrecyは採用（最終公開2024-10）。脆弱性報告または保守停止が判明した場合は代替を選定する。

2026-12-03時点の版・ライセンス・保守状況はレビュー記録として、PoCでADR-0003/0005/0006に確定値を記録する（主な値：gpui-kit 0.12.0 Apache-2.0、suppaftp 13.1.0、russh 0.65.4 以上（RUSTSEC-2026-049x対応）、russh-sftp 4.0.0、rusqlite 0.43.0、keyring 4.2.0、encoding_rsはBSD-3-Clause表示が必要）。

Rust stable、edition 2024候補、Cargo.lock固定。cargo deny/audit/aboutで推移依存・素材含め監査。MIT OR Apache-2.0。寛容型優先、例外は承認。
