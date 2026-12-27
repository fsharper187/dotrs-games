# dotrs-tetris 技術仕様書 01: ドメインモデル・SRS 回転系・不変条件

## 1. 設計原則

`dotrs-tetris` は `dotrs`（`default-features = false`, `features = ["standalone-runtime"]`）および `dotrs-audio`（`default-features = false`）に依存する `#![no_std]` + `alloc` 構成の自己完結型モダン・テトリス実装である。ライセンスは `dotrs-audio` と同一のデュアルライセンス（`MITNC-1.0 OR Commercial`）を採用する。

1. **DDD 値オブジェクト設計と `dotrs-audio` 依存隔離**
   - 算術単位元（`0` / `1`）を除く固定値（盤面寸法・SRS オフセット・重力周期・ロック猶予・得点・周波数・音量・バッファ容量・CLI フラグ等）の直書きを禁止し、各ドメイン型またはオーディオ仕様の関連定数に集約する。
   - `src/domain/`・`src/board.rs`・`src/piece.rs`・`src/game.rs`・`src/render.rs` は `dotrs-audio` に一切依存させない。`dotrs-audio` を参照するのは `src/audio/`・`src/term.rs`（および `src/main.rs` の `--audio-verify` 配線）のみとする。
2. **dotrs コンストラクタ命名規約の厳守**
   - 失敗しない構築のみ `new*` を用い、検証を伴い `Result`（または `Option`）を返す構築は `create*` / `parse*` / `try_*` に統一する。
3. **完全 Panic-Free ＆ 直接添字・範囲スライスゼロ**
   - 製品コードおよび `tests/**` を含む全 `.rs` ファイルで `unwrap(` / `expect(` / `panic!` / `todo!` / `unimplemented!` / `unreachable!` / `assert!` / `assert_eq!` / `assert_ne!` / `split_at` および直接添字・範囲スライスを禁止し、`.get(...)` / `.get_mut(...)`・イテレータ・`checked_*` / `saturating_*` のみを使用する。

---

## 2. モジュール構成と責務境界

全 `.rs` ファイルが `cargo fmt --all` 適用後に 800 行以下に収まるよう、以下の責務に分割する。各モジュールの公開宣言は `pub use` 群（ASCII 昇順）→ `pub mod` 群（ASCII 昇順）の順に整列する。

- `src/main.rs`：`#![no_std]` / `#![no_main]` / `#![forbid(unsafe_code)]` / `dotrs::entry!`、CLI 解析（音声オプション含む）、対話／ヘッドレス／波形検証の振り分け
- `src/audio/mod.rs`：`TetrisAudioEngine`（5ms 周期補充・バス/ミュート/動的テンポ制御・`--audio-verify` 駆動）
- `src/audio/score.rs`：完全オリジナル 5ch MML 定数（`MAIN_BGM_MML`, `VICTORY_JINGLE_MML`, `TOPOUT_JINGLE_MML`）
- `src/audio/sfx.rs`：ファミコン風 8-bit SE パッチ事前登録（`SfxBank`）・`PULSE2` ダッキング・列パン・ピッチ制御
- `src/domain/mod.rs`：ドメイン層再公開ルート（`pub use` 昇順）
- `src/domain/config.rs`：描画パレット・CLI フラグ・スクリプト命令・`AppConfig`（`AudioConfig` 保持）・`DomainError`
- `src/domain/rules.rs`：モード・時間・レベル・ロック猶予・得点・進行状態・乱数シード（時刻・PID 由来で `bcrypt.dll` リンク混入を防止）
- `src/domain/sound.rs`：純粋音声ドメイン型（`MasterVolume`, `MuteState`, `AudioVerifyMode`, `AudioConfig`, `DangerState`, `SoundCue`, `SoundCueQueue`, `AudioBackendLabel`, `AudioStatusHud`, `AudioVerifySummary`）
- `src/domain/space.rs`：盤面寸法・確定座標・相対座標・SRS オフセット・落下距離
- `src/piece.rs`：7 種テトロミノ形状、4 回転状態、SRS 壁蹴り定数表、ビットマスク `SevenBag`、`NextQueue`
- `src/board.rs`：底面基準 `Vec<BoardRow>` 盤面管理、`occupied_height()` 算出、`retain` による添字ゼロ行消去
- `src/game.rs`：純粋状態機械（`dotrs-audio` 非依存、`SoundCueQueue` へイベント記録、`run_headless_with_observer` 対応）
- `src/render.rs`：盤面＋サイド HUD（`SOUND` / `[HURRY!]` / 結果バナー）生成、ヘッドレスおよび `--audio-verify` 出力整形
- `src/term.rs`：5ms ポーリング＋オーディオ波形補充、音声操作キー（`M`, `-/+`）、終了ジングル待機（`R` 再開 / `Q` 終了）
- `tests/main.rs`：E2E エントリ＋既存ゲームロジック E2E 全 8 ケース
- `tests/audio_tests.rs`：音声 CLI・後方互換・Memory 波形検証・ジングル検証 E2E ケース群
- `tests/support.rs`：バイナリ解決・サブプロセス起動・出力検証共通ヘルパ

---

## 3. 座標系・ゲームドメイン型・純粋音声ドメイン型

### 3-1. 盤面座標系（底面基準・上向き正）

- 列座標 `x`：左端 `0`、右端 `width - 1`（右向き `+x`）。
- 行座標 `y`：最下段の床 `0`、可視最上段 `height - 1`（上向き `+y`）。上部余白 `SpawnBufferRows::COUNT = 4` 行。
- 最高占有高さ `Board::occupied_height(&self) -> u16`：全行空なら `0`、床行のみ占有なら `1`、可視最上段占有なら `height`。

### 3-2. 主要ドメイン型と不変条件

| 区分 | ドメイン型 | 関連定数・保証する不変条件 |
| :--- | :--- | :--- |
| **盤面寸法** | `BoardWidth`, `BoardHeight`, `BoardSize` | 幅 `6..=24`（既定 `10`）、可視高さ `8..=40`（既定 `20`）。 |
| **時間・重力** | `FrameInterval`, `SpeedLevel`, `GravityTicks` | 基準 `50ms`、ポーリング `5ms`。レベル `1..=15`（10 ラインごとに +1）。 |
| **接地猶予** | `LockDelayTicks`, `LockResetQuota`, `GroundState` | 猶予 `10` ティック（500ms）、リセット上限 `15` 回。 |
| **消去・得点** | `ClearKind`, `BackToBackState`, `ComboState`, `Score`, `LinesCleared` | 3-Corner T-Spin・B2B 1.5 倍・REN コンボ・Perfect Clear。 |
| **乱数シード** | `RngSeed` | `from_entropy()` は `Stopwatch::get_timestamp()`・`UtcDateTime::now()`・`Environment::process_id()` を混合してシード化し、Windows での `bcrypt.dll` リンク混入を防ぐ。 |
| **音量・ミュート** | `MasterVolume`, `MuteState`, `AudioVerifyMode`, `AudioConfig` | 音量 `0..=100`（既定 `80`、増減幅 `STEP = 5`）、既定ミュート `Unmuted`。 |
| **高積みピンチ** | `DangerState` | `Normal` → `Critical` 突入は `occupied_height >= height - 4`、`Critical` → `Normal` 復帰は `occupied_height <= height - 6`（2 行ヒステリシス）。 |
| **音声イベント** | `SoundCue`, `SoundCueQueue` | 固定長 `CAPACITY = 16` の `[Option<SoundCue>; 16]`。直接添字ゼロ（`.get_mut()` / `.iter_mut()` のみ）、満杯時は安全無視。 |
| **表示用値型** | `AudioBackendLabel`, `AudioStatusHud`, `AudioVerifySummary` | `render.rs` を `dotrs-audio` 非依存に保ちつつ HUD / 検証行を描画する値型。 |

### 3-3. レベル別重力周期テーブル（`SpeedLevel -> GravityTicks`）

| SpeedLevel | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11..=13 | 14..=15 |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **GravityTicks** | 16 | 14 | 12 | 10 | 8 | 7 | 6 | 5 | 4 | 3 | 2 | 1 |

---

## 4. 7 種テトロミノ形状・SRS 壁蹴り・7-Bag 抽選（`src/piece.rs`）

- 7 種（`I, O, T, S, Z, J, L`）、4 回転状態（`North, East, South, West`）。
- SRS 壁蹴りオフセット表：`JLSTZ` 共通 5 候補、`I` 専用 5 候補、`O` は原点のみ。
- `SevenBag`：7 ビットマスク（`FULL_MASK = 0b0111_1111`）＋ `TetrominoKind::ALL` イテレータ走査により完全一様かつ添字ゼロで抽選。`NextQueue` は先読み 3 個を保持。
