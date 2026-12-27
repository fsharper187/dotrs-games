# dotrs-tetris

`dotrs`（非通信最小構成：`standalone-runtime`）および `dotrs-audio`（v0.0.8）を基盤に構築された、**外部クレート依存ゼロ・`#![no_std]`・`#![forbid(unsafe_code)]`・Panic-Free・直接添字ゼロ**の自己完結型ターミナル モダン・テトリスです。

仕様駆動開発とドメイン駆動設計（DDD）の値オブジェクト設計に基づき、盤面寸法・SRS 壁蹴り表・重力周期・ロックディレイ・得点テーブル・音声キュー・音量・高積みピンチ判定を純粋ドメイン層へ集約しています。Windows（MSVC）では `KERNEL32.dll` / `ole32.dll` のみ、Linux（Debian `glibc` / Alpine `musl`）では標準 `libc` のみに動的リンクし、`ws2_32` / `secur32` / `crypt32` / `ncrypt` / `libssl` / `libcrypto` / `libpulse` / `libasound` を一切リンクしません。

## 仕様書

- [仕様書 01: ドメインモデル・SRS 回転系・不変条件](./spec/01-domain-model.md)
- [仕様書 02: ゲーム進行・CLI・描画・E2E 検証仕様](./spec/02-game-and-cli.md)
- [仕様書 03: ファミコン風 5ch 音源・BGM・SE・駆動仕様](./spec/03-audio-and-chiptune.md)

## 主な機能

- **7-Bag 抽選器：** 7 ビットマスク走査（添字ゼロ）により、7 種（`I, O, T, S, Z, J, L`）1 巡を完全一様に供給（先読み `NEXT` 3 個）。
- **SRS 回転系＆壁蹴り：** `I` 専用・`JLSTZ` 共通の 5 候補オフセット表、`O` ミノ原点回転に対応。
- **ゴーストピース＆ホールド：** 着地予測位置の背面表示、1 固定につき 1 回までのホールド入れ替え。
- **ロックディレイ＆リセット上限：** 基準 50ms × 10（500ms）の接地猶予、移動・回転成功リセット最大 15 回、最低到達行更新時の回復。
- **モダン・スコアリング：** 3-Corner T-Spin（0〜3 行）、Back-to-Back（1.5 倍）、REN コンボ（`50 * c * L`）、Perfect Clear（`1800 * L`）。
- **ファミコン風 5ch オリジナル BGM ＆ 8-bit SE：** 外部音声ファイルを一切使わず、`dotrs-audio` の MML シーケンサ（`P1`, `P2`, `TRI`, `NOISE`, `DPCM`）およびカスタム 8-bit シンセパッチでリアルタイム合成。`PULSE2` 非破壊自動ダッキング、レベル・高積みピンチ連動テンポ加速（ピッチ不変）、デバイス不在時の無音 `Null` バックエンド自動退避（`FallbackToNull`）を標準搭載。
- **ゲームモード：** エンドレスの `Marathon` と、指定ライン消去で `Victory` 終了する `Sprint`（`--sprint <1..=999>`）。

## CLI オプションと使用例

| オプション | 説明 |
| :--- | :--- |
| `-h`, `--help` | 使用方法・オプション・キー操作一覧を表示して終了コード `0` で終了 |
| `--width <6..=24>` | 盤面の列幅（既定: `10`） |
| `--height <8..=40>` | 盤面の可視行数（既定: `20`） |
| `--level <1..=15>` | 開始スピードレベル（既定: `1`） |
| `--sprint <1..=999>` | 指定ライン消去で `Victory` クリアとなる Sprint モード |
| `--seed <u64>` | 7-Bag 抽選の決定論的乱数シード（10 進） |
| `--ascii` | ANSI エスケープシーケンスを使用しないプレーン ASCII 描画 |
| `--headless` | 端末制御・スリープを行わず高速実行し、固定キー順サマリと最終盤面を出力 |
| `--script <SEQ>` | ヘッドレス時のカンマ区切り操作スクリプト（例: `"4L,C,H,10W"`） |
| `--max-ticks <1..=1000000>` | ヘッドレス時の最大ティック上限（既定: `10000`） |
| `--mute` | 起動時のマスター状態をミュートで開始（対話中は `M` で解除可能） |
| `--volume <0..=100>` | マスター音量パーセント（既定: `80`） |
| `--audio-verify` | `--headless` 必須。`OutputTarget::Memory` で実オーディオエンジンを駆動し `audio_*` 検証行を出力 |

### 実行例

```sh
# 対話モードで起動（10x20、Marathon、ANSI カラー、5ch BGM/SE）
dotrs-tetris

# ミュート起動・開始音量 60%・プレーン ASCII・40 ライン Sprint で起動
dotrs-tetris --mute --volume 60 --ascii --sprint 40

# ヘッドレスで決定論的にスクリプト実行（既存互換・オーディオ非起動）
dotrs-tetris --headless --seed 42 --script "4L,C,H,10W"

# ヘッドレスで Memory 音源波形検証を有効化して実行
dotrs-tetris --headless --audio-verify --seed 42 --script "4L,C,H,10W"
```

### 対話キー操作

- 左移動: `←` / `A` / `a`
- 右移動: `→` / `D` / `d`
- ソフトドロップ: `↓` / `S` / `s`
- ハードドロップ: `Space`
- 右回転（CW）: `↑` / `X` / `x` / `W` / `w`
- 左回転（CCW）: `Z` / `z`
- ホールド: `C` / `c`
- ミュート切替: `M` / `m`（解除時に UI 確認音）
- 音量ダウン（-5%）: `-` / `_` / `[`
- 音量アップ（+5%）: `+` / `=` / `]`
- 一時停止／再開: `P` / `p`
- リスタート: `R` / `r`
- 終了: `Q` / `q` / `Esc` / `Ctrl+C`

対話モード中に `Victory` または `TopOut` に到達した際は即座にプロセスを切断せず、勝利ファンファーレまたはゲームオーバージングルを再生しながら結果バナーを表示し続けます（`R` で新規セッション再開、`M` / `-` / `+` で音声操作、`Q` / `Esc` / `Ctrl+C` で終了）。

## このフォルダだけを別ディレクトリへコピーして単体ビルド・テストする手順

本フォルダはルートワークスペースに依存しない完全自己完結構成（`Cargo.toml` + `.cargo/config.toml` + `spec/` + `src/` + `tests/`）になっています。

1. `samples/dotrs-tetris` フォルダを任意の別ディレクトリへ丸ごとコピーします（`target/` や `Cargo.lock` はコピー不要）。
2. コピー先の `Cargo.toml` にある `[dependencies]` および `[dev-dependencies]` の `path` を、配置先の `dotrs` および `dotrs-audio` へのパスへ書き換えます。

   ```toml
   [dependencies]
   dotrs = { path = "<dotrs の配置パス>/crates/dotrs", default-features = false, features = ["standalone-runtime"] }
   dotrs-audio = { path = "<dotrs-audio の配置パス>/crates/dotrs-audio", default-features = false }

   [dev-dependencies]
   dotrs = { path = "<dotrs の配置パス>/crates/dotrs", default-features = false, features = ["standalone-runtime", "process"] }
   ```

3. コピー先ディレクトリで以下を実行すると、単体ビルド・同梱 E2E テスト全件を実行できます。

   ```sh
   cargo build
   cargo test
   ```

## デュアルライセンス（`MITNC-1.0 OR Commercial`）と権利帰属方針

本ソフトウェアは `dotrs-audio` と同一の **MIT + NO CLAUDE License (MITNC-1.0)**（[`../../LICENSE-MITNC`](../../LICENSE-MITNC)）と **個別商用ライセンス**（[`../../LICENSE-COMMERCIAL`](../../LICENSE-COMMERCIAL)）の選択制デュアルライセンスで提供されます（標準 MIT ライセンスではありません）。詳細は [`../../LICENSE`](../../LICENSE) を参照してください。

- BGM・ジングル・効果音はすべて外部音声ファイル不使用の完全オリジナル合成です。
- 単独著作権保持およびサプライチェーン安全性維持のため、**外部からの Pull Request（コードおよび文書の提出）は一切受け付けておりません**。

## 免責事項・商標について

本プロジェクトは独立した個人の研究開発プロジェクトであり、以下の第三者企業・団体とは一切関係ありません（提携、承認、後援、支援等を受けたものではありません）。

- Microsoft Corporation（`.NET`, `C#`, `Windows`, `WASAPI` 等の名称は各社の商標または登録商標です）
- Google LLC（`Gemini` 等の名称は同社の商標または登録商標です）
- Anthropic, PBC（`Claude` 等の名称は同社の商標または登録商標です）
- 任天堂株式会社（ファミリーコンピュータ／ファミコン等の名称は同社の商標または登録商標です）
- The Tetris Company, LLC（テトリス／Tetris 等の名称は同社の商標または登録商標です）
