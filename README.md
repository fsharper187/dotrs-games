# dotrs-games

`dotrs` v1.3 および `dotrs-audio` v0.0.8 を基盤とする、**外部クレート依存ゼロ・`#![no_std]`・`#![forbid(unsafe_code)]`・Panic-Free・直接添字ゼロ**の自己完結型ゲームコレクションです。

ルートに `[workspace]` を置かない **1 サンプル ＝ 1 自己完結フォルダ** 構成を採用しており、各ゲームフォルダ単体を別ディレクトリへコピーしてもそのままビルド・テストできます。

## 収録ゲーム

| ゲーム | パス | 概要 |
| :--- | :--- | :--- |
| **`dotrs-tetris`** | [`samples/dotrs-tetris`](./samples/dotrs-tetris) | 7-Bag・SRS 壁蹴り・ホールド・T-Spin 対応モダン・テトリス。完全オリジナル 5ch ファミコン風 MML BGM（メインループ・勝利ファンファーレ・ゲームオーバージングル）・8-bit 効果音（SE）・`PULSE2` 非破壊自動ダッキング・レベル／高積みピンチ連動テンポ加速を搭載。 |
| **`dotrs-snake`** | [`samples/dotrs-snake`](./samples/dotrs-snake) | 仕様駆動＋DDD 値オブジェクト設計スネークゲーム。外周ワープ・180 度逆走防止・速度段階加速・全マス到達クリアに対応し、完全オリジナル 5ch MML BGM 3 曲（G メジャー／ミクソリディアン、`SpeedLevel` 連動テンポ加速）と全 17 種（19 パッチ）固有 8-bit 効果音・32 フレーム無音暖機を搭載。 |

## 完全オリジナル音声合成について

本リポジトリに含まれるすべての BGM・ジングル・効果音（SE）は、**外部音声ファイルを一切使用せず** `dotrs-audio` の MML シーケンサおよびシンセサイザ DSP でリアルタイム合成される完全オリジナル楽曲・音響です。既存のいかなる商用ゲーム作品・民謡・クラシック楽曲の旋律や編曲も一切含みません。

## 3 環境一括検証・リンク監査・ソース品質機械監査

Windows MSVC、WSL `dotrs-debian`（glibc）、WSL `dotrs-alpine`（musl）の全 3 環境で、Phase 1（本体ビルド秒数）・Phase 2（テストビルド秒数）・E2E テスト実行・ネイティブ動的リンク監査・ソースコード機械品質監査を一括実行します。

```sh
cargo test-all
```

特定サンプルのみ検証する場合は引数を指定します。

```sh
cargo test-all dotrs-tetris
```

### ネイティブ動的リンク監査基準

- **禁止 8 ライブラリ（全 3 環境で出現 0 件必須）**：`ws2_32`, `secur32`, `crypt32`, `ncrypt`, `libssl`, `libcrypto`, `libpulse`, `libasound`
- **許可ライブラリ**：
  - Windows MSVC：`KERNEL32.dll`, `ole32.dll`（WASAPI COM 初期化用）のみ
  - Linux Debian（glibc）：`libc.so.6`（および出力される場合の動的ローダ `ld-linux*`）のみ
  - Linux Alpine（musl）：`libc.musl-*`（および出力される場合の動的ローダ `ld-musl*`）のみ

## デュアルライセンス（`MITNC-1.0 OR Commercial`）

本ソフトウェアは `dotrs-audio` と同一の **MIT + NO CLAUDE License (MITNC-1.0)**（`LICENSE-MITNC`）と **個別商用ライセンス**（`LICENSE-COMMERCIAL`）の選択制デュアルライセンスで提供されます（標準 MIT ライセンスではありません）。詳細は [`LICENSE`](./LICENSE)・[`LICENSE-MITNC`](./LICENSE-MITNC)・[`LICENSE-COMMERCIAL`](./LICENSE-COMMERCIAL) を参照してください。

- 商用ライセンスに関するお問い合わせ窓口：
  - リポジトリ：https://github.com/fsharper187/dotrs-games
  - オーナーアカウント：https://github.com/fsharper187

## 外部 Pull Request 非受付方針

単独著作権保持およびサプライチェーン安全性維持のため、本リポジトリでは **外部からの Pull Request（コードおよび文書の提出）を一切受け付けておりません**。

## 商標免責

本プロジェクトは独立した個人の研究開発プロジェクトであり、以下の第三者企業・団体とは一切関係ありません（提携、承認、後援、支援等を受けたものではありません）。

- Microsoft Corporation（`.NET`, `C#`, `Windows`, `WASAPI` 等の名称は各社の商標または登録商標です）
- Google LLC（`Gemini` 等の名称は同社の商標または登録商標です）
- Anthropic, PBC（`Claude` 等の名称は同社の商標または登録商標です）
- 任天堂株式会社（ファミリーコンピュータ／ファミコン等の名称は同社の商標または登録商標です）
- The Tetris Company, LLC（テトリス／Tetris 等の名称は同社の商標または登録商標です）
