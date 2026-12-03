# データモデル（論理設計案）
TOML: schema_version, locale, theme, density, startup, keybindings, transfer defaults, log level, window state。原子的保存と旧版バックアップ。SQLite: 専用ワーカー、外部キー、トランザクション、移行前バックアップ。

| entity | 主な属性 |
|---|---|
| profiles | id, group_id, protocol, host, port, username, credential_ref, initial_paths, encoding, options |
| groups/bookmarks | id, parent/profile_id, name, path |
| jobs | id, profile_id, direction, source, destination, temp_path, backup_name, replace_step, state, bytes, source_fingerprint, attempts, priority, verification, error |
| history | job_id, outcome, timestamps, verification |
| sync_profiles | id, roots, direction, exclusion_rules, delete_enabled |
| sync_baseline | sync_id, relative_path, local_fingerprint, remote_fingerprint, last_success |
| hash_cache | endpoint, path, size, mtime, algorithm, digest, observed_at |
| backups | id, original_path, backup_path, endpoint, created_at, fingerprint |
| trust | protocol, host, port, kind（ssh_host_key / tls_pin）, algorithm, fingerprint_sha256, accepted_at |

認証秘密はDB/TOMLに置かず参照IDのみ。通常はOSユーザーデータ領域、ポータブルは実行ファイル近傍data/、portable.markerと起動引数（優先順位は提案として引数優先）。保護できない媒体では秘密保存を拒否または非保存。ログと一時領域は分離。時刻はUTC＋精度/由来、リモート名は可逆情報保持。replace_stepはADR-0007の退避改名手順の進捗を先行記録し、再起動時の復旧に使う。DBの物理DDLはPoC後。未解決の属性追加（history bytes、backups job_id、sync_baselineのディレクトリ・削除記録）はopen-issues参照。
