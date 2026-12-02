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
| 共通 | tracing, tracing-subscriber, tracing-appender, thiserror, anyhow, rust-i18n, uuid, chrono | 必要性確認 |
| テスト | proptest, criterion, testcontainers | Dockerと実機 |

Rust stable、edition 2024候補、Cargo.lock固定。cargo deny/audit/aboutで推移依存・素材含め監査。MIT OR Apache-2.0。寛容型優先、例外は承認。
