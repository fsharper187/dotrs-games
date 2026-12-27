# dotrs-tetris 技術仕様書 03: ファミコン風 5ch 音源・BGM・SE・駆動仕様

## 1. 全体アーキテクチャ（方式 A：5ms メインループ周期補充）

`dotrs-audio` v0.0.8 を `default-features = false` で参照し、アプリ側で追加スレッドを立てず `term.rs` の 5ms 周期ポーリングループから `TetrisAudioEngine::pump(&mut self)` を呼び出して `AudioOutputStream` の水位を補充する。

```text
GameSession (純粋状態機械 / dotrs-audio 非依存)
    │ SoundCueQueue (固定長 16 スロット / ヒープ確保ゼロ / 添字ゼロ)
    ▼
TetrisAudioEngine (src/audio/mod.rs)
    ├─ SongScore 事前コンパイル済み 3 曲 (src/audio/score.rs)
    ├─ SfxBank 事前登録済み 27 パッチ (src/audio/sfx.rs)
    ├─ AudioMixer (48kHz / 2ch / 16 synth + 4 clip voices / PolynomialCubic リミッタ)
    └─ AudioOutputStream (EventAsync / FallbackToNull / buffer=4096 / target=2048)
```

### 1-1. ストリーム・ミキサ定数

| 区分 | 定数名 | 値 | 用途 |
| :--- | :--- | :--- | :--- |
| **ストリーム** | `SAMPLE_RATE_HZ` | `48_000` | 出力サンプルレート |
| **ストリーム** | `CHANNELS` | `2` | ステレオ出力 |
| **ストリーム** | `STREAM_BUFFER_FRAMES` | `4_096` | リングバッファ容量（約 85.3ms） |
| **ストリーム** | `TARGET_BUFFERED_FRAMES` | `2_048` | 先読み目標水位（約 42.7ms） |
| **ストリーム** | `DECLICK_DECAY_FRAMES` | `64` | アンダーラン脱クリック減衰 |
| **ミキサ** | `MAX_SYNTH_VOICES` / `MAX_CLIP_VOICES` | `16` / `4` | ボイスプール容量 |
| **ミキサ** | `PARAMETER_SMOOTHING_FRAMES` | `32` | バスゲイン／パン平滑化 |
| **ミキサ** | `LIMITER_THRESHOLD` / `LIMITER_CEILING` | `0.85` / `0.98` | ステレオリンクピークリミッタ |
| **バス基準** | `BUS_GAIN_BGM` / `SFX` / `UI` | `0.72` / `0.92` / `0.85` | 各サブバス初期ゲイン |

- 対話モード時は `OutputTarget::Hardware` + `DriveMode::EventAsync` + `DeviceFallbackPolicy::FallbackToNull`（Windows: `Wasapi` / `Shared`、Linux: `PulseThenAlsa`）で起動する。デバイス不在環境では無音 `Null` バックエンドへ安全退避し、HUD に `SOUND: OFF [No Device]` を表示してプレイを継続する。
- `with_chiptune_enabled(false)`・`with_general_synth_enabled(false)` を指定し、BGM シーケンサと SE ボイスプールのみを駆動する。

---

## 2. 完全オリジナル 5ch チップチューン楽曲（`src/audio/score.rs`）

外部音声ファイルを一切使用せず、既存商用作品・民謡・クラシック定番曲の旋律・編曲とも無関係な完全オリジナル 5ch スコア（`P1`, `P2`, `TRI`, `NOISE`, `DPCM`）を `MAIN_BGM_MML`・`VICTORY_JINGLE_MML`・`TOPOUT_JINGLE_MML` として定数定義し、エンジン初期化時に `parse_mml_song_with_quota` で事前コンパイルする。

| 定数名 | ループモード | テンポ・構成 |
| :--- | :--- | :--- |
| `MAIN_BGM_MML` | `SequencerLoopMode::Infinite` | `t146`、2 小節イントロ＋`$`＋16 小節 A/B ループ（全 5ch 拍数一致） |
| `VICTORY_JINGLE_MML` | `SequencerLoopMode::OneShot` | `t160`、3 小節勝利ファンファーレ |
| `TOPOUT_JINGLE_MML` | `SequencerLoopMode::OneShot` | `t116`、2 小節ゲームオーバージングル |

---

## 3. レベル・高積みピンチ連動リアルタイムテンポ変速

`mixer.set_bgm_tempo_scale(scale)` により、音高を変えず再生速度のみをリアルタイム制御する。

- メイン BGM 基準倍率：`base = 1.00 + ((level - 1) as f32) * 0.02`（Level 1 で `1.00x` 〜 Level 15 で `1.28x`）。
- 高積みピンチ時（`DangerState::Critical`）：`min(base * 1.18, 1.50)`。
- `Victory` / `TopOut` ジングル再生時は必ず等倍 `1.00` に戻してから `SequencerLoopMode::OneShot` で再生する。

---

## 4. ファミコン風 8-bit SE と `PULSE2` 非破壊自動ダッキング（`src/audio/sfx.rs`）

全 SE パッチは `SfxBank::register_all` で事前登録し、発音時は `PatchId` と `VoicePlayParams` のみでヒープ確保ゼロ発音する。

- **基本操作**：`MoveHorizontal`（duty 25%・列パン `-0.35..=+0.35`）、`Rotate`（壁蹴り `pitch_scale = 1.12`）、`Rotate { t_spin_ready: true }`（高域 duty 12.5% チャイム重畳＋`PULSE2` ダッキング）、`SoftDropStep`、`HardDrop`（急降下スイープ＋`impact` 2 ボイス同時・距離ゲイン補正 `0.70..=0.88`）、`PieceLanded`、`PieceLocked`（トーン＋ノイズ）、`HoldSwap` / `HoldRejected`。
- **消去・ボーナス**：`Single` / `Double` / `Triple`（`Double` / `Triple` は `PULSE2` ダッキング）、`Quad`（duty 12.5% ビブラート上昇＋バンドパスノイズフラッシュ＋`PULSE2` ダッキング）、`TSpinZero`〜`TSpinTriple`（段数別 `pitch_scale` `1.00 / 1.12 / 1.26 / 1.41`＋ノイズ＋`PULSE2` ダッキング）、`ComboState::Chain(c)`（半音上昇最大 +12 半音）、`BackToBackState::Active` 高域きらめき、`perfect_clear` ロングファンファーレ（`PULSE2` ダッキング）。
- **進行・UI**：`LevelUp`（`PULSE2` ダッキング）、`DangerChanged(Critical)`（`alert`＋`PULSE2` ダッキング）、`PauseToggled` / ミュート解除ブリップ（`MixerBus::Ui`）、`GameEnded(TopOut)`（`TOPOUT_JINGLE_MML`＋ローパスノイズ衝撃音）。

---

## 5. `--headless --audio-verify` 検証方式

- `OutputTarget::Memory`（48kHz / 2ch / 4,096 フレーム）で実エンジンを駆動し、キュー発火ステップごとに `480` フレーム（10ms 分、上限 `96,000` フレーム）、`Victory` / `TopOut` 到達時は追加 `2,400` フレーム（50ms 分）をレンダリング＆ポンプする。
- `captured_device_samples()` が非空・全サンプル有限かつ `[-1.0, 1.0]`・絶対値ピーク `> 0.001` を満たす場合に `audio_waveform_ok=true` と判定する。
