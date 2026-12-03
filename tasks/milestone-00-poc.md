# v0.0 技術検証

前提：文書レビュー承認。各項目をGitHub Issueに展開可能。実サーバー接続なし（Docker結合のみ、test-plan「結合テスト環境」）。依存追加ごとに必要性・ライセンス・保守・脆弱性・build.rs/proc macro有無を記録。PoCコードは正式4 crates骨格上に置き、検証用コードは各crateの`examples/`に置く。

実施順はGUI可否を最優先で判断するため A→B→C→D→E。段階B完了時にGPUI継続可否の中間判断を受ける。

## A 基盤
- [x] TASK-M00-000: ワークスペース骨格（app/core/protocols/infrastructure）、rust-toolchain.toml、mise（補助ツール）、deny.toml / 合格: 依存方向が規定どおり、fmt・Clippy・test・deny・audit成功

## B GUI（Windows実機を主、macOS/Linuxは確認）
- [x] TASK-M00-001: Windows x64 GPUI Kit起動 / 合格: 実機起動、版・ビルド時間・サイズ記録
- [ ] TASK-M00-002: macOS ARM64/Linux x64起動 / 合格: 各OS起動（macOS実機がない場合は要相談）
- [x] TASK-M00-004: GPUI/Tokio連携 / 合格: 長時間ダミー処理中もUI応答100ms以内、bounded channel進捗、キャンセル伝播
- [x] TASK-M00-003: 10万件一覧 / 合格: 滑らかなスクロール、絞り込み500ms以内（中央値・p95）、メモリ記録
- [ ] TASK-M00-007: 日本語IME / 合格: 変換・確定・候補位置が正常（Windows必須、他OS記録）
- [ ] TASK-M00-005: OSファイラーD&D（取り込み・持ち出し） / 合格: 動作、または独自実装の工数とunsafe範囲を見積り
- [ ] TASK-M00-006: クリップボードファイル操作 / 合格: 同上

## C 通信（Docker）
- [ ] TASK-M00-008: FTP / 合格: 一覧・転送・最終応答確認
- [ ] TASK-M00-009: FTPS Explicit/Implicit / 合格: 接続・転送、TLSセッション再利用要求サーバーで動作、不正証明書拒否
- [ ] TASK-M00-017: 証明書指紋ピン留め（ADR-0008） / 合格: 明示承認後のみ接続、指紋変更で停止
- [ ] TASK-M00-010: SFTPパスワード・秘密鍵・パスフレーズ・keyboard-interactive・ssh-agent / 合格: 各認証成功・誤認証拒否、ホスト鍵変更時停止、Xserver類似（10022・公開鍵のみ）で動作
- [ ] TASK-M00-018: SSH execハッシュ（ADR-0009） / 合格: 許可リストのコマンドのみ、特殊文字パスで注入なし、非対応時に明示
- [ ] TASK-M00-011: 途中再開・並列 / 合格: 強制切断後の再開でハッシュ一致
- [ ] TASK-M00-012: Shift_JIS FTP名 / 合格: バイト列を往復保持、変換不能は警告停止
- [ ] TASK-M00-013: 安全な置換・退避改名手順（ADR-0007） / 合格: サーバー別能力表を作成、各段階の中断注入で既存データ消失なし

## D 保存・資格情報
- [ ] TASK-M00-015: OS資格情報ストア / 合格: ダミー資格情報で保存・取得・削除、ストア不在時は非保存へ
- [ ] TASK-M00-016: 暗号化保管庫 / 合格: 平文なし、改ざん・誤パスワード拒否、Argon2idパラメータ測定と承認

## E まとめ
- [ ] TASK-M00-014: ポータブルサイズ・起動 / 合格: 配布60MB・コールド起動1秒以内（暫定）、未達は例外承認

## 成果物
docs/poc/（各タスクの環境・手順・結果・証跡）、docs/poc/capability-matrix.md、ADR 0002〜0009追記・新設（GPUI/Tokio連携はADR-0010）、requirements・open-issues・traceability・test-plan・CHANGELOG更新、Cargo.lock、deny.toml。

完了：証跡、テスト、ADR、制約、レビュー、次段階承認。
