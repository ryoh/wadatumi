# wadatumi — Claude Code instructions
最初に docs/requirements.md、open-issues.md、roadmap.md、architecture.md、security.md、test-plan.md を読み、残りの文書もレビューする。矛盾・不明点・技術リスクを列挙しユーザーに確認。承認前にコード生成や実サーバー接続を行わない。承認後はv0.0のみ開始。

要件が正本。設計案は未確定事項を上書きしない。4 crates、GUIから通信直接呼出禁止、core具体実装非依存。安全なRust、unsafeは根拠、UI非ブロック、ストリーミング。秘密平文禁止、TLS/SSH検証、失敗時既存ファイル保護、無断テレメトリー禁止。依存追加は必要性・ライセンス・脆弱性確認。機能とマイルストーン両方でレビュー。日本語文書、英語コメント/識別子。要件ID・テスト・ADR・追跡表を更新。rsync等の範囲外機能を実装しない。品質ゲートはdevelopment-guide参照。
