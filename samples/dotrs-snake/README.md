# dotrs-snake

`dotrs`（非通信最小構成：`standalone-runtime`）および `dotrs-audio`（v0.0.8）を基盤に構築された、**外部クレート依存ゼロ・`#![no_std]`・`#![forbid(unsafe_code)]`・Panic-Free・直接添字ゼロ**の自己完結型ターミナル スネークゲームです。

仕様駆動開発とドメイン駆動設計（DDD）の値オブジェクト設計に基づき、盤面寸法・座標・ワープ判定・速度段階・得点・音声イベント・音量・BGM テンポ倍率を純粋ドメイン層へ集約しています。Windows（MSVC）では `KERNEL32.dll` / `ole32.dll` のみ（`bcrypt.dll` 非混入）、Linux（Debian `glibc` / Alpine `musl`）では標準 `libc` のみに動的リンクし、`ws2_32` / `secur32` / `crypt32` / `ncrypt` / `libssl` / `libcrypto` / `libpulse` / `libasound` を一切リンクしません。

## 仕様書

- [仕様書 01: ドメインモデル・型設計規約](./spec/01-domain-model.md)
- [仕様書 02: ゲーム状態機械・BGM/全19種SE・CLI・E2E 検証仕様](./spec/02-game-and-cli.md)

## 主な機能

- **決定論的スネークゲーム本体：** 外周衝突（`solid`）／外周ワープ（`wrap`）、180 度逆走防止、尻尾退避自己衝突判定、捕食加速（Lv1〜Lv10）、全マス制覇 `victory` クリア。
- **完全オリジナル 5ch ファミコン風 BGM ＆ ジングル 3 曲：** 外部音声ファイルを一切使用せず、`dotrs-audio` の MML シーケンサ（`P1`, `P2`, `TRI`, `NOISE`, `DPCM`）でリアルタイム合成。G メジャー／ミクソリディアンの軽快なメイン BGM（`SpeedLevel` 連動 `1.00x..=1.36x` ピッチ不変加速）、D メジャー盤面制覇ファンファーレ、ゲームオーバージングルを搭載。
- **全 17 種（計 19 個の完全固有パッチ）8-bit 効果音：** 4 方向ターン個別音色、ワープポータル、リンゴ噛みつきノイズ＋段階上昇チャイム、速度上昇／最高速度到達、壁激突（重低音＋爆発）、自己衝突（電撃ザップ）、制覇スパークル、一時停止／再開・ミュート解除・音量変更／端到達・リスタート UI 音を全種別音色で実装。
- **32 フレーム無音暖機＆デバイス不在フォールバック：** 初期バススムーザーを無音状態で収束させるため、`--mute` / `--volume 0` 時は完全無音（非ゼロサンプル `0`）。WSL 等のデバイス不在環境では無音 `Null` へ安全退避し、`SOUND: OFF [No Device]` 表示でプレイ継続可能。

## CLI オプションと使用例

| オプション | 説明 |
| :--- | :--- |
| `-h`, `--help` | 使用方法・キー操作・オプション一覧を表示して終了コード `0` で終了 |
| `--width <6..60>` | 盤面の幅（既定: `20`） |
| `--height <6..60>` | 盤面の高さ（既定: `15`） |
| `--seed <u64>` | 乱数シード（省略時: ヘッドレスは既定固定値、対話モードは非 CSPRNG 混合シード） |
| `--wrap` | 外周ワープを有効化（省略時: 外周衝突で終了） |
| `--ascii` | ANSI カラーシーケンスを使用しないプレーン ASCII 描画 |
| `--headless` | 端末制御・待機を行わず高速実行し、結果サマリと最終盤面を標準出力へ出力 |
| `--script <SEQ>` | 操作列スクリプトを実行（指定時はヘッドレスを暗黙有効化。例: `"3R,2D,L,U"`） |
| `--max-ticks <1..100000>` | ヘッドレス実行時の最大ティック数（既定: `5000`） |
| `--mute` | 起動時のマスター状態をミュートで開始（対話中は `M` で解除可能） |
| `--volume <0..=100>` | マスター音量パーセント（既定: `80`） |
| `--audio-verify` | `--headless` 必須。`OutputTarget::Memory` で実オーディオエンジンを駆動し `audio_*` 検証行を出力 |

### 実行例

```sh
# 対話モードで起動（20x15、ANSI カラー、壁衝突あり、5ch BGM/SE）
dotrs-snake

# ミュート起動・開始音量 60%・外周ワープ・プレーン ASCII で起動
dotrs-snake --mute --volume 60 --wrap --ascii --width 24 --height 16

# ヘッドレスで決定論的にスクリプト実行（既存互換・オーディオ非起動）
dotrs-snake --headless --width 6 --height 6 --seed 42 --script "3R"

# ヘッドレスで Memory 音源波形検証を有効化して実行
dotrs-snake --headless --audio-verify --width 6 --height 6 --seed 42 --wrap --script "3R"
```

### 対話キー操作

- 移動: 矢印キー（`↑` `↓` `←` `→`）または `W` `A` `S` `D`（大小文字両対応）
- 一時停止／再開: `P` / `p`
- リスタート: `R` / `r`
- ミュート切替: `M` / `m`（解除時に UI 確認音）
- 音量ダウン（-5%）: `-` / `_` / `[`
- 音量アップ（+5%）: `+` / `=` / `]`
- 終了: `Q` / `q` / `Esc` / `Ctrl+C`

対話モード中に `victory` / `wall_collision` / `self_collision` に到達した際は即座に終了せず、ジングルを最後まで再生しながら結果バナーを表示し続けます（`R` でリスタート、`M` / `-` / `+` で音声操作、`Q` / `Esc` / `Ctrl+C` で終了）。

## このフォルダだけを別ディレクトリへコピーして単体ビルド・テストする手順

本フォルダはルートワークスペースに依存しない完全自己完結構成（`Cargo.toml` + `.cargo/config.toml` + `spec/` + `src/` + `tests/`）になっています。

1. `samples/dotrs-snake` フォルダを任意の別ディレクトリへ丸ごとコピーします（`target/` や `Cargo.lock` はコピー不要）。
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
