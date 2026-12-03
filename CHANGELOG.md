# Changelog

## Unreleased
- STEP 1〜8の要件・基本設計・主要詳細設計案を統合。実装未開始。
- 2026-12-03 文書レビュー反映：要件0.2-draft（期限移動・新規要件・明確化）、ADR 0007〜0009新設、追跡表・テスト計画・タスク・状態遷移図・ER図・未確定事項を更新、v0.0 PoC計画を具体化。
- 2026-12-03 PoC段階A（TASK-M00-000）：4 crates骨格、rust-toolchain.toml（1.100.1）、mise（cargo-deny 0.22.2、cargo-audit 0.23.0）、deny.toml（ライセンス・脆弱性・取得元・依存方向）、.gitattributes（LF統一）を追加。品質ゲートすべて成功。
- 2026-12-03 PoC段階B（TASK-M00-001）：gpui-kit =0.12.0 を導入し最小ウィンドウを実装。Windows x64 実機で起動合格（クリーンビルド 93.9 秒、exe 19.5 MB）。ライセンス例外と保守終了勧告8件の ignore を承認のうえ反映、日時処理は jiff を採用。
