# 基本アーキテクチャ
4 crates: app（GPUI Kit、起動、画面状態、DI）、core（モデル、ports、ユースケース、転送・比較・同期・バックアップ）、protocols（FTP/FTPS/SFTP）、infrastructure（ローカルFS、DB、設定、認証、OS）。app→全crate、protocols/infrastructure→core、coreは具体実装非依存。循環禁止。CLIは将来appとは別の入口。

## 非同期
TokioランタイムとGPUIイベント橋渡し。bounded channel、キャンセル、進捗通知を集約。CPUハッシュ・同期DBは専用ワーカー等でUIから隔離。FTPは制御接続を並列ワーカー間で共有しない。SFTPはチャネル能力を検証。大量一覧は逐次取得・仮想化、バックプレッシャーを設ける。

## 共通ポート（設計案）
FileSystem: capabilities, list(stream), stat/lstat, open_read(offset), begin_write(offset), finalize_write, rename, remove, mkdir, permissions, hash。FTP最終応答を確認してから成功扱い。FsPathはローカルOS型とリモートの生バイト/エンコード情報を分離。能力は接続先単位で管理し、resume upload/download、hash algorithms（FTP拡張・SSH exec）、atomic replace（posix-rename等）、rename over existing、mtime、permissions、symlink、copyを区別。未対応を明示。

## 転送
キュー永続化→競合確認→一時転送→通信完了確認→検証→バックアップ→再stat→置換→完了記録。再開前に元と一時ファイルの識別・サイズ・変更を確認し、不確実なら再転送。置換の原子性を保証できないサーバーでは退避改名手順（ADR-0007：旧ファイルを退避名へ改名→一時ファイルを正式名へ改名→再stat・検証→退避削除、各段階をDBに先行記録し途中失敗は退避から復旧）を用い、改名自体が不可なら停止。再起動時Running等はInterruptedへ、置換中は実体照合して復旧。ローカル側の一時ファイル経由置換はv0.1から（REQ-TR-002）。転送ワーカーの再接続は転送側（REQ-TR2-007）、閲覧セッションの自動再接続はREQ-CON2-003。並列4、最大16、接続15秒、無応答60秒、256KiBバッファは暫定。

## 比較・同期
高速比較はサイズ/日時による推定。詳細は共通アルゴリズムのハッシュ（FTP拡張コマンド、またはSFTP接続時に許可リスト化したSSH execハッシュコマンド、ADR-0009）、不可なら明示承認したダウンロードで計算。状態は一致確認済、簡易一致未検証、内容不一致、片側のみ、日時のみ差、未確認/エラー。日時新旧は内容の正しさを保証しない。キャッシュは接続先・パス・サイズ・日時・アルゴリズム等で識別し厳密比較では再取得。双方向は前回成功時の両側状態を基準に、双方変更・削除対変更・初回不明は競合。除外・走査失敗は削除に変換しない。プレビューは不変計画、実行前に再検証。シンボリックリンクは既定で追跡しない案。大小文字衝突・禁止名・リンク循環・変換不能名は検出して競合扱い（REQ-FS-005）。削除既定オフ。
