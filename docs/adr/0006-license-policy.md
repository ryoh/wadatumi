# ADR 0006: ライセンス

状態：方針承認済み、実装詳細・依存はPoC待ち。

決定：MIT OR Apache-2.0、寛容型優先、例外承認。

理由：保守性・安全性・ポータブル配布との整合。

結果（TASK-M00-000、2026-12-03）：
- `deny.toml`の許可ライセンスは MIT、Apache-2.0、Apache-2.0 WITH LLVM-exception、BSD-2-Clause、BSD-3-Clause、ISC、Zlib、Unicode-3.0。これ以外（例：CC0-1.0、MPL-2.0、OFL）は個別承認のうえ`exceptions`または許可一覧へ追加する。
- 脆弱性は常にエラー、unmaintained・unsoundは全依存で報告、yankedは拒否。取得元はcrates.ioのみ（gitは個別承認）。
- 依存の記録はdocs/poc/dependency-review.mdに残す。
- 同梱素材（フォント・アイコン）と配布物の著作権表示はcargo-about等で段階Eまでに検証する。

代替比較・残りの検証証跡：PoC後追記。証跡：docs/poc/TASK-M00-000.md
