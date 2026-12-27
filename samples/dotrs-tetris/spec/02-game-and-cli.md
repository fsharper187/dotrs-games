# dotrs-tetris 技術仕様書 02: ゲーム進行・CLI・描画・E2E 検証仕様

## 1. ゲーム状態遷移と音声イベント発火（`src/game.rs`）

1. **スポーン・TopOut・リスタート**
   - `GameSession::new` 時（および `Restart` 時）に `SoundCue::SessionStarted { level }` を記録する。
   - Block Out（出現時重複）または Lock Out（可視外固定）発生時は `PlayPhase::Ended(EndReason::TopOut)` および `SoundCue::GameEnded { reason: TopOut }` を記録する。
2. **操作・接地・ロック・ホールド**
   - 移動成立時のみ `MoveHorizontal { col, width }`（壁衝突時は発火しない）。
   - 回転成立時に `Rotate { wall_kick, t_spin_ready }`（SRS 非ゼロオフセットで `wall_kick = true`、`T` ミノ 3-Corner 成立で `t_spin_ready = true`）。
   - 空中から接地状態へ遷移した瞬間に `PieceLanded`。
   - ソフトドロップ 1 段成功で `SoftDropStep`、ハードドロップで `HardDrop { distance }`（直後のロックでは `PieceLocked` を二重発火させない）。通常自動ロック時は `PieceLocked`。
   - ホールド成功で `HoldSwap`、1 固定内再試行拒否時は `HoldRejected`。
3. **消去・レベルアップ・ピンチ・Sprint 勝利**
   - 3-Corner T-Spin・B2B（1.5 倍）・REN コンボ・Perfect Clear を計算し、`ClearKind` 成立時に `LineClear { kind, b2b, combo, perfect_clear }` を記録する。
   - レベル上昇時は `LevelUp { new_level }`、Sprint 目標到達時は `PlayPhase::Ended(EndReason::Victory)` ＋ `GameEnded { reason: Victory }` を記録する。
   - 固定・行消去後に `DangerState::evaluate` で `Normal ⇄ Critical` 変化した場合のみ `DangerChanged { state }` を記録する。
4. **一時停止**
   - `TogglePause` で `PauseToggled { paused }` を記録する。

---

## 2. CLI オプション仕様（`src/main.rs`）

| オプション | 引数・有効範囲 | 既定値 | 説明 |
| :--- | :--- | :--- | :--- |
| `-h`, `--help` | なし | - | ヘルプを表示して終了コード `0` |
| `--width <N>` | `6..=24` | `10` | 盤面の列幅 |
| `--height <N>` | `8..=40` | `20` | 盤面の可視行高さ |
| `--level <N>` | `1..=15` | `1` | 開始スピードレベル |
| `--sprint <N>` | `1..=999` | なし（Marathon） | 指定ライン消去で `Victory` 終了 |
| `--seed <N>` | `u64`（10 進） | 時刻・PID 由来シード | 7-Bag 乱数シード |
| `--ascii` | なし | 無効（ANSI カラー） | プレーン ASCII 描画 |
| `--headless` | なし | 無効（対話モード） | 非対話高速実行・サマリ出力 |
| `--script <SEQ>` | カンマ区切り命令列 | 空 | ヘッドレス操作スクリプト |
| `--max-ticks <N>` | `1..=1000000` | `10000` | ヘッドレス最大ティック上限 |
| `--mute` | なし | 無効（`Unmuted`） | 起動時マスターミュート |
| `--volume <N>` | `0..=100` | `80` | マスター音量パーセント |
| `--audio-verify` | なし（`--headless` 必須） | 無効 | Memory 音源で実エンジン駆動し `audio_*` 検証行を出力 |

- **後方互換性**：`--headless` が `--audio-verify` なしで指定された場合、`--mute` や `--volume` の併用有無にかかわらずオーディオエンジンを起動せず、既存のヘッドレス出力と 1 文字の差異もなく完全一致させる。
- **異常系**：`--audio-verify` を `--headless` なしで指定した場合、および `--volume` の範囲外・非数値・値欠落時は、標準エラーへ日本語エラーを出力して終了コード `1` で終了する。

---

## 3. 対話モード HUD・キー操作・結果ジングル待機（`src/render.rs` / `src/term.rs`）

- **サイド HUD 追加項目**：
  - `SOUND: ON 80% [WASAPI]`（`WASAPI` / `PULSE` / `ALSA` / `MEM`）、ミュート中 `SOUND: MUTED (80%)`、デバイス不在時 `SOUND: OFF [No Device]`。
  - `DangerState::Critical` 中は `LEVEL` 行の横に `[HURRY!]`（カラー時赤強調、ASCII 時プレーン）。
  - 操作ガイドに `M:Mute -/+:Vol` を追記。
- **追加キーバインド**：
  - `M` / `m`：マスターミュート切替（解除時に UI 確認音を発音）
  - `-` / `_` / `[`：マスター音量 `-5%`（下限 `0%`）
  - `+` / `=` / `]`：マスター音量 `+5%`（上限 `100%`）
- **結果待機仕様**：
  - 対話プレイ中に `Victory` / `TopOut` に達した際、プロセスを即終了せず、`VICTORY! [R:Restart / Q:Quit]` または `GAME OVER [R:Restart / Q:Quit]` を表示したまま 5ms ポーリング＆`audio.pump()` ループを継続してジングルを再生する。
  - 結果待機中は `R`/`r`（新規開始＋メイン BGM 先頭再開）、`M`/`m`・`-`・`+`（音声操作）、`Q`/`q`/`Esc`・`Ctrl+C`（即時終了）を受理する。

---

## 4. ヘッドレス出力と `--audio-verify` 出力

`--headless --audio-verify` 指定時のみ、`combo=` 行の直後・`board:` 行の直前に以下の固定 4 行を追加出力する。

```text
audio_backend=Memory
audio_cues=12
audio_frames=5760
audio_waveform_ok=true
```

---

## 5. E2E テスト分割構成（`tests/`）

- `tests/support.rs`：バイナリ解決・サブプロセス起動・レポート解析・盤面走査共通ヘルパ
- `tests/main.rs`：既存ゲームロジック E2E 全 8 ケース＋`audio_tests::run_audio_e2e_cases` 呼び出し
- `tests/audio_tests.rs`：
  1. 音声 CLI ヘルプ・`--volume` 境界値（`0`, `80`, `100`）・異常系および `--headless` なし `--audio-verify` 拒否
  2. `--audio-verify` なし時の既存ヘッドレス出力完全一致（`--mute --volume 40` 併用時含む）
  3. `--audio-verify` での操作 SE・ホールド拒否・ポーズ・ライン消去の `Memory` 波形検証および `--mute` 無音検証
  4. Sprint 1 ライン `Victory` ファンファーレおよび連続ハードドロップ `TopOut` ジングルの波形検証
  5. `--volume 0` 無音検証
