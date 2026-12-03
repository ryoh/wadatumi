# ADR 0001: 構成

状態：方針承認済み、実装詳細・依存はPoC待ち。

決定：4 cratesモジュラーモノリス。過剰分割回避。

理由：保守性・安全性・ポータブル配布との整合。

結果（TASK-M00-000、2026-12-03）：
- パッケージ名は `wadatumi-app`（bin `wadatumi`）、`wadatumi-core`、`wadatumi-protocols`、`wadatumi-infrastructure`。`core` は標準ライブラリのcrate名と衝突するため接頭辞を付ける。
- 依存方向（app→全crate、protocols/infrastructure→core、coreは他workspace crateに非依存）は、cargo-denyの`[bans] deny`＋`wrappers`で機械的に検査する。違反の注入で検出を確認した。
- 段階B以降、GUI crate（gpui-kit等）は`wrappers = ["wadatumi-app"]`で、通信crate（suppaftp、russh等）は`wrappers = ["wadatumi-protocols"]`で使用元を制限し、「GUIから通信を直接呼ばない」「coreは具体実装に依存しない」を同じ仕組みで担保する。
- workspace lintsで`unsafe_code = "deny"`。unsafeが必要な箇所（例：OS D&D）は該当crateで根拠を記して局所的に許可する。

代替比較・残りの検証証跡：PoC後追記。証跡：docs/poc/TASK-M00-000.md
