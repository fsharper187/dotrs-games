# dotrs-snake 仕様書 01: ドメインモデル・型設計規約

## 1. 設計方針（値オブジェクトによる不変条件の型表現）

`dotrs-snake` は仕様駆動開発とドメイン駆動設計（DDD）の値オブジェクト（Value Object / Newtype）パターンを組み合わせ、ゲームルール上の制約と音声関連の不変条件を `src/domain/` の各モジュールへ集約する。ライセンスは `dotrs-audio` と同一のデュアルライセンス（`MITNC-1.0 OR Commercial`）を採用する。

### ルール D1: ロジック内のマジックリテラル禁止
- `domain`・`game`・`render`・`term`・`main`・`audio` の処理ロジック内に、意味を持つ生の数値・文字・文字列・真偽値モードフラグ（例: `20`, `15`, `140`, `10`, 周波数、秒数、デューティ比、ゲイン、バッファ容量等）を直書きすることを禁止する。
- 既定値・境界値・増分・描画記号・時間間隔・終了理由・音声パラメータは、すべて対応するドメイン型または `PatchSpec` / `SfxMixSpec` の関連定数（`pub const` / `const`）および `enum` バリアントとして定義する。
- ゼロ初期化・イテレータ走査・単位増減（`checked_add(1)` / `checked_sub(1)` 等）における算術単位元 `0` / `1`（および `0.0` / `1.0`）のみ、式中の数値リテラルとして許容する。

### ルール D2: Parse, don't validate（コンストラクタ規約）
- ドメイン型の内部プリミティブフィールドは非公開とし、関連定数または検証付きコンストラクタ経由でのみインスタンスを生成する。
- `dotrs` 共通命名規約に従い、失敗しない構築のみ `new*` を使用し、`Result` または `Option` を返す失敗し得る構築には `create*` / `parse*` / `try_*` を使用する（`fn new* -> Result` は全面禁止）。

### ルール D3: コアロジック層のプリミティブ露出ゼロと `dotrs-audio` 依存隔離
- 純粋ドメイン層 `src/domain/`、純粋状態機械 `src/game.rs`、純粋描画層 `src/render.rs` は **`dotrs-audio` に一切依存させない**。`dotrs-audio` を参照するのは `src/audio/`・`src/term.rs`（および `src/main.rs` の `--audio-verify` 配線）のみとする。
- 純粋状態機械 `src/game.rs` の公開構造体フィールドおよび公開関数の引数・戻り値には、生のプリミティブ型（`u8`〜`usize`, `i32`, `bool`, `char`, `&str`）を露出させない。

---

## 2. モジュール構成（公開宣言昇順整列・全ファイル 800 行以下）

- `src/domain/mod.rs`：ドメイン層再公開ルート（`pub use` ASCII 昇順 → `mod` ASCII 昇順）
- `src/domain/board.rs`：盤面寸法・座標・ワープ通過情報・移動方向・実効ターン変化・蛇エンティティ・餌状態
- `src/domain/config.rs`：描画パレット・CLI フラグ・実行モード・`AppConfig`（`AudioConfig` 保持）・`DomainError`
- `src/domain/scoring.rs`：捕食数・スコア・速度段階・ティック間隔・非 CSPRNG 乱数シード・進行フェーズ・入力スクリプト
- `src/domain/sound.rs`：`dotrs-audio` 非依存の純粋音声ドメイン型・固定長イベントキュー・HUD / 検証サマリ値型

---

## 3. ドメイン型カタログ（`src/domain/`）

### 3-1. 盤面空間・座標（`board.rs`）

| 型名 | 種別 | 関連定数・不変条件・主要操作 |
| :--- | :--- | :--- |
| `BoardWidth` | 値オブジェクト (`u16`) | `MIN = 6`, `MAX = 60`, `DEFAULT = 20`。`create` / `parse`。 |
| `BoardHeight` | 値オブジェクト (`u16`) | `MIN = 6`, `MAX = 60`, `DEFAULT = 15`。`create` / `parse`。 |
| `CellCount` | 値オブジェクト (`u16`) | 盤面の総セル数（最大 `60 * 60 = 3600`）または未占有セル数。 |
| `BoardSize` | 値オブジェクト | `BoardWidth` と `BoardHeight` の組。`CENTER_DIVISOR = 2`。全セル・行・列イテレータを提供。 |
| `ColIndex` / `RowIndex` | 値オブジェクト (`u16`) | それぞれ `0..width` / `0..height` の範囲内のみを表現する座標成分。 |
| `WrapCrossed` / `StepOutcome` | `enum` | `WrapCrossed::{No, Yes}` と `StepOutcome::{BlockedByWall, Moved { pos, wrapped }}`。 |
| `CellPos` | 値オブジェクト | `(ColIndex, RowIndex)` の組。`col()`, `step_with_wrap_info(...) -> StepOutcome`, `step(...) -> Option<Self>` を提供。 |

### 3-2. 移動・壁ルール・蛇・餌（`board.rs`）

| 型名 | 種別 | 関連定数・不変条件・主要操作 |
| :--- | :--- | :--- |
| `Direction` | `enum` | `Up`, `Down`, `Left`, `Right`。`INITIAL = Direction::Right`。`is_opposite` で 180 度逆走を判定。 |
| `TurnChange` | `enum` | `Unchanged`, `Changed(Direction)`。同方向連打や逆走無視時の不要な SE 発火を防ぐ。 |
| `TurnIntent` | 値オブジェクト | `committed` と `queued` を保持。`queue_turn(&mut self, candidate) -> TurnChange` は逆走でなくかつ `queued` と異なる場合のみ `Changed` を返す。 |
| `WallRule` | `enum` | `Solid`（既定: 外周衝突で終了）、`Wrap`（外周通過時に反対端へワープ）。 |
| `SnakeLength` | 値オブジェクト (`u16`) | `INITIAL = 3`。常に `1` 以上かつ `CellCount` 以下。 |
| `SnakeBody` | エンティティ値 | 頭から尻尾先端までの連続 `CellPos` 列を `Queue<CellPos>` で保持。直接添字ゼロ。 |
| `AdvanceKind` | `enum` | `MoveOnly`（尾が 1 マス抜ける・自己衝突判定から尾先端を除外）、`Grow`（餌捕食・尾が残る）。 |
| `FoodState` | `enum` | `Placed(CellPos)`, `BoardFull`。 |

### 3-3. スコア・速度・非 CSPRNG 乱数シード・ティック進行（`scoring.rs`）

| 型名 | 種別 | 関連定数・不変条件・主要操作 |
| :--- | :--- | :--- |
| `ApplesEaten` | 値オブジェクト (`u16`) | `ZERO = 0`, `PER_SPEEDUP = 3`。 |
| `Score` | 値オブジェクト (`u32`) | `ZERO = 0`, `PER_APPLE = 10`。 |
| `SpeedLevel` | 値オブジェクト (`u8`) | `INITIAL = 1`, `MAX = 10`。`min(INITIAL + apples / PER_SPEEDUP, MAX)`。 |
| `TickInterval` | 値オブジェクト (`u16`) | `INITIAL_MS = 140`, `STEP_DECREMENT_MS = 10`, `MIN_MS = 50`, `POLL_SLEEP_MS = 5`。 |
| `RngSeed` | 値オブジェクト (`u64`) | `DEFAULT = 0x5EED_5A4E_2026_0103`。**`from_entropy()` は Windows での `bcrypt.dll` リンク混入を防ぐため OS CSPRNG を呼ばず、`Stopwatch::get_timestamp()`・`UtcDateTime::now().unix_nanos()`・`Environment::process_id()` を回転 XOR 混合して `Random::from_seed` で初期化する。** |
| `TickCount` / `TickLimit` | 値オブジェクト (`u32`) | `MIN = 1`, `MAX = 100_000`, `DEFAULT = 5_000`。 |
| `EndReason` / `PlayPhase` | `enum` | `victory` / `wall_collision` / `self_collision` / `user_quit` / `tick_limit_reached` / `script_completed`。 |
| `PlayerCommand` / `InputScript` | `enum` / 値オブジェクト | `U`, `D`, `L`, `R`, `W`, `P`, `Q` と反復接頭辞 `<N><CMD>`（`1..=1000`）。 |

### 3-4. 純粋音声ドメイン型（`sound.rs`）

| 型名 | 種別 | 関連定数・不変条件・主要操作 |
| :--- | :--- | :--- |
| `VolumeStepOutcome` | `enum` | `Changed`（音量変化あり）、`AtLimit`（`0%` / `100%` 端張り付き）。 |
| `MasterVolume` | 値オブジェクト (`u8`) | `MIN = 0`, `MAX = 100`, `DEFAULT = 80`, `STEP = 5`, `INITIAL = Self(80)`。`create`, `parse`, `try_step_up`, `try_step_down`, `as_percent`。 |
| `MuteState` | `enum` | `Unmuted`, `Muted`。`toggle`, `is_muted`。 |
| `AudioVerifyMode` | `enum` | `Disabled`, `MemoryVerify`。 |
| `AudioConfig` | 値オブジェクト | `volume: MasterVolume`, `initial_mute: MuteState`, `verify_mode: AudioVerifyMode`。 |
| `BgmTempoScale` | 値オブジェクト (`f32`) | `BASE_RATIO = 1.00`, `STEP_PER_LEVEL = 0.04`, `MAX_RATIO = 1.36`, `NORMAL = Self(1.00)`。`from_speed(SpeedLevel)` で Lv1 `1.00x` 〜 Lv10 `1.36x` を算出。 |
| `SessionStartKind` | `enum` | `Initial`（起動時）、`Restart`（`R` キー再開始時）。 |
| `PauseState` | `enum` | `Running`, `Paused`。 |
| `SoundCue` | `enum` | `SessionStarted`, `TurnAccepted`, `PortalWrapped`, `AppleEaten`, `SpeedUp`, `MaxSpeedReached`, `PauseToggled`, `GameEnded`。 |
| `SoundCueQueue` / `SoundCueDrain` | 固定長キュー | `CAPACITY = 16` の `[Option<SoundCue>; 16]`。`.get_mut()` / `.iter_mut()` のみ（ヒープ確保ゼロ・直接添字ゼロ）。 |
| `AudioBackendLabel` | `enum` | `Wasapi`, `Pulse`, `Alsa`, `Memory`, `NoDevice`, `Disabled`。`hud_tag()` は `WASAPI` / `PULSE` / `ALSA` / `MEM` / `No Device` / `Disabled`、`verify_tag()` は `Memory` 時に `"Memory"`。 |
| `AudioStatusHud` | 値オブジェクト | 対話 HUD 用（`backend`, `mute`, `volume`）。 |
| `AudioVerifySummary` | 値オブジェクト | `--audio-verify` 用（`backend`, `cues`, `frames`, `nonzero_samples`, `peak_micro`, `waveform_ok`）。 |
