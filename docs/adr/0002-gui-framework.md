# ADR 0002: GUI

状態：方針承認済み、実装詳細・依存はPoC待ち。

決定：GPUI Kit＋独自部品。PoCで代替要否判断。

理由：保守性・安全性・ポータブル配布との整合。

結果（途中経過）：
- gpui-kit `=0.12.0`（gpui-pre 0.3.15）を完全固定で採用。features は gpui-pre, component, assets, x11。使用は app クレートに限定（deny.toml bans）。
- TASK-M00-001（2026-12-03）：Windows x64 実機で起動に合格。クリーンビルド 93.9 秒（Ryzen 7 9800X3D）、exe 19.5 MB。証跡：docs/poc/TASK-M00-001.md
- 推移依存807件、許可外ライセンスと保守終了勧告は承認のうえ対応（ADR 0006）。
- 継続の可否は段階B完了時（IME・D&D・クリップボード・10万件一覧の結果）に判断する。

代替比較・残りの検証証跡：PoC後追記。
