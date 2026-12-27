# dotrs-snake 仕様書 02: ゲーム状態機械・BGM/全19種SE・CLI・E2E 検証仕様

## 1. モジュール構成と依存境界

全 `.rs` ファイルは `#![forbid(unsafe_code)]`・完全 Panic-Free・直接添字および範囲スライスゼロとし、`cargo fmt --all` 適用後で 800 行以内（目安 200〜520 行）に収める。

| ファイル | 責務 |
| :--- | :--- |
| `src/main.rs` | `#![no_std]` / `#![no_main]` / `dotrs::entry!`、CLI 解析（`--mute`, `--volume`, `--audio-verify` 含む）、対話／ヘッドレス／波形検証の振り分け |
| `src/domain/*` | `01-domain-model.md` で定義した全純粋ドメイン型（`dotrs-audio` 非依存） |
| `src/game.rs` | 純粋状態機械 `GameSession`（`dotrs-audio` 非依存、`SoundCueQueue` 記録、`run_headless_with_observer` 対応） |
| `src/render.rs` | 対話フレーム描画（`SOUND:` HUD・結果待機バナー・操作ガイド）＆ ヘッドレスレポート出力（`dotrs-audio` 非依存） |
| `src/term.rs` | 5ms ポーリング＋`audio.pump()` 駆動、音声キー（`M`, `-/+`）、終了時ジングル再生＆ `R`/`Q` 待機 |
| `src/audio/mod.rs` | `GameAudioEngine`（Hardware / Memory 初期化、32 フレーム無音暖機、`BgmTempoScale` 連動、波形検証） |
| `src/audio/score.rs` | 完全オリジナル 5ch チップチューン MML 3 曲（`MAIN_BGM_MML`, `VICTORY_JINGLE_MML`, `GAME_OVER_JINGLE_MML`） |
| `src/audio/patches.rs` | 全 19 個の完全固有 `SynthPatch` 構築（`PatchSpec` 定数集約・マジックリテラルゼロ） |
| `src/audio/sfx.rs` | `SfxBank`（19 `PatchId` 事前登録）とイベント別発音・パン・ピッチ制御 |
| `tests/main.rs` | 既存 7 E2E ケース完全維持＋`audio_e2e::run_audio_e2e_cases` 呼び出し |
| `tests/audio_e2e.rs` | 音声 CLI・後方互換・32 フレーム暖機完全無音・音量比較・ワープ／衝突／クリア波形 E2E 検証 |

### Cargo 依存方針
- `[dependencies]`：
  - `dotrs = { path = "../../../dotrs/crates/dotrs", default-features = false, features = ["standalone-runtime"] }`
  - `dotrs-audio = { path = "../../../dotrs-audio/crates/dotrs-audio", default-features = false }`
- `[dev-dependencies]`：
  - `dotrs = { path = "../../../dotrs/crates/dotrs", default-features = false, features = ["standalone-runtime", "process"] }`
- 本体バイナリは Windows MSVC で `KERNEL32.dll` / `ole32.dll` のみ（`bcrypt.dll` 0 件）、Linux Debian で `libc.so.6` のみ、Linux Alpine で `libc.musl-x86_64.so.1` のみに動的リンクする。

---

## 2. 音声アーキテクチャと駆動仕様（方式 A）

- `src/term.rs` の 5ms ポーリングループ（`TickInterval::POLL_SLEEP_MS = 5`）で毎周期 `audio.pump()` を呼び、`AudioMixer::fill_stream_up_to(&mut stream, 2_048)`（48,000 Hz / 2ch / リングバッファ `4_096` フレーム / 脱クリック減衰 `64` フレーム）でゼロアロケーション補充する。
- 対話モード：`OutputTarget::Hardware` + `DriveMode::EventAsync` + `DeviceFallbackPolicy::FallbackToNull`（Windows: `Wasapi` / `Shared`、Linux: `PulseThenAlsa`）。デバイス不在環境では無音 `Null` へ安全退避し、`SOUND: OFF [No Device]` を表示してプレイを継続する。
- ミキサ設定：`MAX_SYNTH_VOICES = 16`, `MAX_CLIP_VOICES = 4`, `PARAMETER_SMOOTHING_FRAMES = 32`, `with_chiptune_enabled(false)`, `with_general_synth_enabled(false)`, `MasterLimiterConfig`（`threshold = 0.85`, `ceiling = 0.98`）, `SoftClipMode::PolynomialCubic`。
- バス基準ゲイン：`Bgm = 0.72`, `Sfx = 0.92`, `Ui = 0.85`。
- **初期 32 フレーム無音暖機**：初期音量・ミュート状態を `MixerBus::Master` へ設定した直後、かつ **`play_bgm_score` を呼ぶ前**に無音状態で `32` フレーム（`64` サンプル）分の空レンダリングを実行して線形スムーザーを収束させる。これにより `--mute` / `--volume 0` 実行時の非ゼロサンプル数が厳密に `0` となることを保証する。

---

## 3. 完全オリジナル 5ch チップチューン MML 3 曲（`src/audio/score.rs`）

既存の商用ゲーム楽曲・クラシック・民謡および `dotrs-tetris` の全楽曲と一切重複しない完全オリジナル書き下ろし。

| 定数名 | ループモード | 調性・テンポ・構成 |
| :--- | :--- | :--- |
| `MAIN_BGM_MML` | `SequencerLoopMode::Infinite` | G メジャー／ミクソリディアン、`t138`、2 小節イントロ＋`$`＋12 小節ポップ・ファンクループ（`P1`, `P2`, `TRI`, `NOISE`, `DPCM`）。`PULSE2` ダッキング中も `P1 + TRI + NOISE + DPCM` でグルーヴが完結する。 |
| `VICTORY_JINGLE_MML` | `SequencerLoopMode::OneShot` | D メジャー、`t144`、2 小節の盤面完全制覇ファンファーレ。 |
| `GAME_OVER_JINGLE_MML` | `SequencerLoopMode::OneShot` | `t176`、2 小節のコミカル＆レトロアーケード下降カデンツジングル。 |

- **テンポ連動**：メイン BGM 再生中は `BgmTempoScale::from_speed(SpeedLevel)` により Lv1 `1.00x` 〜 Lv10 `1.36x`（1 レベルあたり `+0.04x`）へピッチ不変でリアルタイム加速する。ジングル再生時およびリスタート時は `1.00x` へ戻す。

---

## 4. 全 17 種（計 19 固有パッチ）8-bit 効果音仕様（`src/audio/patches.rs` & `sfx.rs`）

| # | パッチ名 | 発火条件 | バス / ダッキング | 音色特徴 |
| :-: | :--- | :--- | :--- | :--- |
| 1 | `turn_up` | 実効進行予定方向が `Up` へ変化した時のみ | `Sfx` / なし | 25% `RawSteps` パルス・D5・上向き短ステップ・頭 X パン |
| 2 | `turn_down` | 実効進行予定方向が `Down` へ変化した時のみ | `Sfx` / なし | 50% `RawSteps` パルス・G4・下向き短スイープ・頭 X パン |
| 3 | `turn_left` | 実効進行予定方向が `Left` へ変化した時のみ | `Sfx` / なし | 12.5% `RawSteps` ナローパルス・A4・HPF クリック・頭 X パン |
| 4 | `turn_right` | 実効進行予定方向が `Right` へ変化した時のみ | `Sfx` / なし | `RawSteps` 三角波・C5・上向き短ステップ・頭 X パン |
| 5 | `wrap_portal` | `--wrap` 時に外周境界を跨いでワープしたティック | `Sfx` / なし | `PolyBlep` `Saw` 急上昇スイープ＋ビブラート＋BPF スイープ・ワープ先 X パン |
| 6 | `eat_apple_crunch` | リンゴ捕食（レイヤ 1） | `Sfx` / なし | 極短 `WhiteNoise` BPF スイープ噛みつきアタック・餌 X パン |
| 7 | `eat_apple_chime` | リンゴ捕食（レイヤ 2） | `Sfx` / `PULSE2` | 50% `RawSteps` パルス 2 音上昇（完全 5 度）。`(apples - 1) % 3` で `0` / `+2` / `+4` 半音上昇・餌 X パン |
| 8 | `speed_up` | リンゴ 3 個ごとの速度上昇（Lv2〜Lv9） | `Sfx` / `PULSE2` | 12.5% `RawSteps` パルス高速上昇＋レベル連動微少ピッチ加算 |
| 9 | `max_speed_reached` | 最高速度 `SpeedLevel::MAX`（Lv10）到達 | `Sfx` / `PULSE2` | 25% `PolyBlep` パルス・オクターブ跳躍＋高速ビブラート |
| 10 | `wall_crash_thud` | 壁激突（`WallCollision`）レイヤ 1 | `Sfx` / なし | `RawSteps` 三角波 `130 Hz -> 36 Hz` 重低音パンチ |
| 11 | `wall_crash_burst` | 壁激突（`WallCollision`）レイヤ 2 | `Sfx` / なし | `PinkNoise` LPF `2200 Hz -> 150 Hz` 爆発クラッシュ |
| 12 | `self_bite_zap` | 自己衝突（`SelfCollision`）専用 | `Sfx` / なし | `RawSteps` `Saw` `780 Hz -> 120 Hz` 下降＋ビブラート＆矩形波トレモロ＋BPF 電撃音 |
| 13 | `victory_sparkle` | 全マス制覇（`Victory`）達成 | `Sfx` / なし | `PolyBlep` `Sine` 高域上昇＋ビブラートのスパークル音 |
| 14 | `ui_pause_on` | `P` で一時停止 | `Ui` / なし | 50% `PolyBlep` パルス下降（G5 → D5）＋ `pause_bgm_sequencer()` |
| 15 | `ui_pause_off` | `P` で再開 | `Ui` / なし | 50% `PolyBlep` パルス上昇（D5 → G5）＋ `resume_bgm_sequencer()` |
| 16 | `ui_unmute` | `M` でミュート解除（`Muted -> Unmuted`） | `Ui` / なし | `PolyBlep` `Sine` 高域ベル・ピン音 |
| 17 | `ui_volume_step` | `-` / `+` で音量変化（5% 刻み） | `Ui` / なし | `PolyBlep` 三角波ゲージ音（音量 `0..=100%` に比例して `0..=+12` 半音変化） |
| 18 | `ui_volume_limit` | `0%` / `100%` 端張り付き時 | `Ui` / なし | `RawSteps` 三角波の低音バウンド音 |
| 19 | `ui_restart` | `R` で新規セッション再開 | `Ui` / なし | 25% `PolyBlep` パルスの爽快なスタート上昇チャイム |

※同方向連打および 180 度逆走無視時は 1〜4 のいずれも発火しない。

---

## 5. CLI・対話操作・HUD・結果待機仕様

| オプション | 引数・範囲 | 既定値 | 説明 |
| :--- | :--- | :--- | :--- |
| `-h`, `--help` | なし | - | ヘルプ表示＋終了コード `0` |
| `--width <N>` | `6..=60` | `20` | 盤面幅 |
| `--height <N>` | `6..=60` | `15` | 盤面高さ |
| `--seed <u64>` | 10 進 `u64` | ヘッドレス固定値／対話非 CSPRNG 混合 | 乱数シード |
| `--wrap` | なし | 無効（`solid`） | 外周ワープ有効化 |
| `--ascii` | なし | 無効（ANSI カラー） | プレーン ASCII 描画 |
| `--headless` | なし | 無効 | 非対話高速実行・サマリ出力 |
| `--script <SEQ>` | カンマ区切り命令列 | なし | 操作列実行（`--headless` 暗黙有効） |
| `--max-ticks <N>` | `1..=100000` | `5000` | ヘッドレス最大ティック上限 |
| `--mute` | なし | 無効（`Unmuted`） | 起動時マスターミュート |
| `--volume <N>` | `0..=100` | `80` | マスター音量パーセント |
| `--audio-verify` | なし（`--headless` 必須） | 無効 | Memory 音源で波形検証し `audio_*` 行を追加出力 |

- **ヘッドレス後方互換**：`--audio-verify` 未指定時はハードウェア音声デバイスを一切開かず、標準出力もコピー元から 1 文字・1 行も変更しない。
- **`--audio-verify` 異常系**：`--headless` を伴わずに `--audio-verify` を指定した場合（`--script` のみ指定時を含む）、および `--volume` の範囲外・非数値・値欠落は標準エラーへ日本語理由を出力して終了コード `1` で終了する。
- **対話キー**：矢印 / `WASD`（移動）、`P`（一時停止／再開）、`R`（リスタート）、`M`（ミュート切替）、`-`/`_`/`[`（音量 -5%）、`+`/`=`/`]`（音量 +5%）、`Q`/`Esc`/`Ctrl+C`（終了）。
- **HUD `SOUND:` 表記（`dotrs-tetris` 統一）**：
  - 再生中：`SOUND: ON 80% [WASAPI]`（`WASAPI` / `PULSE` / `ALSA` / `MEM`）
  - ミュート中：`SOUND: MUTED (80%)`（音量変更時もミュート状態は維持し内部音量値を更新）
  - デバイス不在：`SOUND: OFF [No Device]`
- **結果待機**：対話モードで `Victory` / `WallCollision` / `SelfCollision` に到達した際は即終了せず、`VICTORY! [R] Restart / [Q] Quit` または `GAME OVER [R] Restart / [Q] Quit` を表示しながら 5ms ポーリング＋`audio.pump()` を継続し、ジングル終了まで聴取可能にする。`R` で新規再開、`M`/`-`/`+` で音声操作、`Q`/`Esc`/`Ctrl+C` で終了。

---

## 6. ヘッドレス出力フォーマットと `--audio-verify` 追加行

`--headless --audio-verify` 指定時のみ、`wall=` 行の直後・盤面外枠 `+---+` の直前に以下 6 行を固定順で追加出力する。

```text
audio_backend=Memory
audio_cues=<u64>
audio_frames=<u64>
audio_nonzero_samples=<u64>
audio_peak_micro=<u64>
audio_waveform_ok=<true|false>
```

---

## 7. E2E テスト仕様（`tests/main.rs` + `tests/audio_e2e.rs`）

既存の全 7 ケース（CLI ヘルプ・不正引数、右壁衝突決定論、外周ワープ、180 度逆走無視、捕食・加速・自己衝突、6x6 ハミルトン閉路全マス到達クリア、ティック上限・中断）を完全維持した上で、`tests/audio_e2e.rs` で以下 7 ケースを追加検証する（計 14 ケース PASS）：

1. 音声 CLI ヘルプ表記・`--volume` 境界値（`0`, `80`, `100`）・異常系拒否（`101`, `-1`, `abc`, 値欠落、`--headless` 無し `--audio-verify` 単体および `--script` 併用時）
2. `--audio-verify` 無し時の既存ヘッドレス出力完全一致（`--mute --volume 40` 併用時含む・`audio_` 行 0 件）
3. 通常走行・4 方向ターン（`U,L,D,R`）・一時停止／再開（`P,P`）・捕食・加速での波形生成（`audio_backend=Memory`, `audio_frames > 0`, `audio_nonzero_samples > 0`, `audio_waveform_ok=true`）
4. `--mute` および `--volume 0` での 32 フレーム暖機完全無音（`audio_frames > 0`, `audio_nonzero_samples=0`, `audio_peak_micro=0`, `audio_waveform_ok=false`）
5. `--volume 40` と `--volume 100` の出力ピーク比較（`peak_micro(100) > peak_micro(40)`）
6. 外周ワープ通過・壁激突・自己衝突の各イベントでの非ゼロ波形生成＆正常完走
7. 6x6 ハミルトン閉路 35 周による最高速度 Lv10 到達＋全マス制覇 `Victory` での非ゼロ波形生成＆正常完走
