# ADR 0010: GPUI と Tokio の連携方式

状態：採用（2026-12-03、TASK-M00-004 で Windows x64 実機合格。実行中の UI 最大遅延 49ms、キャンセル即時）。

背景：転送・ハッシュ計算などの長時間処理を UI から隔離し、UI 応答 100ms 以内（REQ-PERF-007）、進捗通知、キャンセル（REQ-TR-001）を満たす必要がある。core は非同期ランタイムに依存してはならない（ADR 0001）。

決定：
- Tokio の multi-thread ランタイム（ワーカー2本、`thread_name = wadatumi-worker`）を app の composition root で1つ作り、GUI セッション中保持する。tokio は `=` 固定ではなく `1.54.1` 以上（features: rt-multi-thread, sync, time。default-features 無効）。
- CPU 処理は `spawn_blocking` で Tokio のブロッキングプールに置く。
- core は `ProgressSink`（進捗ポート）、`CancellationFlag`（`Arc<AtomicBool>` による協調キャンセル）、`run_steps`（同期のジョブ実行）だけを持ち、Tokio に依存しない。
- 進捗は容量16の bounded `tokio::sync::mpsc` で送る。送信は `try_send` とし、満杯なら更新を捨てて件数を数える（ジョブを止めない。最新値が古い値を置き換える）。
- 結果は `oneshot` で返す。Tokio の sync プリミティブは実行器に依存しないため、GUI 側は GPUI の `cx.spawn` 内で直接 await する。
- UI 応答の測定：UI スレッドで 16ms 周期のタイマーを回し、遅延の最大値を表示する（イベントループが止まった時間に相当）。

検討した代替：
- tokio-util の `CancellationToken`：依存追加が必要で、core に置けない。`AtomicBool` で十分。
- `tokio::sync::watch`：最新値だけを渡す用途に適するが、要件で bounded channel を明記しているため mpsc＋破棄方式とした。転送実装時に再評価する。

結果・制約：
- tokio 1.54.1 は gpui-kit-assets（gpui-pre-reqwest）経由ですでに依存グラフにあり、直接依存の追加でcrateは増えない。
- 使用元が多いため、cargo-deny の `wrappers` で「core が tokio を使わない」を強制できない。core の `[dependencies]` に外部 crate がないことをレビューで確認する。
- GUI スタックに HTTP クライアント（reqwest / hyper）が含まれる。無断外部通信なし（REQ-REL-003）を段階Eまでに通信監視で確認する。

検証証跡：docs/poc/TASK-M00-004.md。macOS / Linux での再確認は TASK-M00-002 で行う。
