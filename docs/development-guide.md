# 開発ガイド
Rust stable（rust-toolchain.tomlで版固定）、補助ツール（cargo-deny、cargo-audit等）はmise（mise.toml／mise.lock）で版固定。Git、Docker、各OSビルド環境をPoCで確定。Windows実機でGUI検証を行う。.mcp.jsonはリポジトリ管理し、npxパッケージは版を固定する（@modelcontextprotocol/server-githubは2025.4.8で保守終了のため、後継のgithub/github-mcp-serverへの移行を検討）。main＋機能別ブランチ、Markdownロードマップ＋GitHub Issues、SemVer＋CHANGELOG。日本語設計書、英語識別子・コメント。ソースは当面非公開。初期コード/CIは本成果物に含めない。

各機能：要件確認→設計/テスト→最小実装→テスト→レビュー→追跡表更新。各マイルストーン：実行物、受入結果、既知問題、ADR、承認。cargo fmt --all -- --check、cargo clippy --workspace --all-targets -- -D warnings、cargo test --workspace、cargo deny check、cargo audit。CIで3OSビルド・テスト、秘密はCIに露出させない。配布はWindows ZIP/EXE、macOS .app、Linux AppImage等を検証しREADME/ライセンスを同梱。手動置換更新。
