#![no_std]
#![no_main]
#![forbid(unsafe_code)]
#![allow(non_snake_case)]
#![windows_subsystem = "console"]

extern crate alloc;

mod audio_tests;
mod support;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use dotrs::System::Console;
use dotrs::System::IO::PathBuf;

use crate::support::{
    count_filled_cells, draw_kind_at, ensure_eq_str, ensure_eq_u64, ensure_true, field_str,
    field_u64, find_first_occupied_row, find_io_pair_seed, find_non_o_seed, parse_report,
    piece_span_width_on_bottom, require_failure, require_success, resolve_tetris_binary, run_case,
};

fn kind_bit(tag: &str) -> Result<u8, String> {
    match tag {
        "I" => Ok(1 << 0),
        "O" => Ok(1 << 1),
        "T" => Ok(1 << 2),
        "S" => Ok(1 << 3),
        "Z" => Ok(1 << 4),
        "J" => Ok(1 << 5),
        "L" => Ok(1 << 6),
        other => Err(format!("未知のミノ識別子: '{other}'")),
    }
}

/// 現在の出現ミノと最初の 14 個（2 巡分）の 7-Bag 順を抽出する。
fn collect_two_bags(bin: &PathBuf, seed: &str) -> Result<Vec<String>, String> {
    let mut seq = Vec::new();
    for i in 0..14 {
        seq.push(draw_kind_at(bin, seed, i)?);
    }
    Ok(seq)
}

fn verify_bag_mask(items: &[String], label: &str) -> Result<(), String> {
    let mut mask = 0u8;
    for item in items {
        let bit = kind_bit(item)?;
        ensure_true(
            (mask & bit) == 0,
            &format!("{label}: 重複ミノ '{item}' を検出しました"),
        )?;
        mask |= bit;
    }
    ensure_eq_u64(mask as u64, 0b0111_1111, label)
}

fn test_help_and_cli_validation(bin: &PathBuf) -> Result<(), String> {
    let help = require_success(bin, &["--help"], "--help")?;
    for token in [
        "--width",
        "--height",
        "--level",
        "--sprint",
        "--seed",
        "--ascii",
        "--headless",
        "--script",
        "--max-ticks",
    ] {
        ensure_true(
            help.contains(token),
            &format!("--help に '{token}' が含まれていません"),
        )?;
    }
    let short_help = require_success(bin, &["-h"], "-h")?;
    ensure_true(
        short_help.contains("--headless"),
        "-h に --headless がありません",
    )?;

    require_failure(bin, &["--width", "5"], "--width 下限未満")?;
    require_failure(bin, &["--width", "25"], "--width 上限超過")?;
    require_failure(bin, &["--height", "7"], "--height 下限未満")?;
    require_failure(bin, &["--height", "99"], "--height 上限超過")?;
    require_failure(bin, &["--level", "0"], "--level 範囲外")?;
    require_failure(bin, &["--sprint", "0"], "--sprint 範囲外")?;
    require_failure(bin, &["--max-ticks", "0"], "--max-ticks 範囲外")?;
    require_failure(bin, &["--script", "99X"], "--script 不正命令")?;
    require_failure(bin, &["--script", "0L"], "--script 反復 0")?;
    require_failure(bin, &["--unknown"], "未知フラグ")?;
    require_failure(bin, &["--width"], "値欠落")?;
    require_failure(bin, &[], "非 TTY 引数なし起動")
}

fn test_seven_bag_and_determinism(bin: &PathBuf) -> Result<(), String> {
    let seq = collect_two_bags(bin, "42")?;
    ensure_true(
        seq.len() == 14,
        &format!("14 個取得できませんでした: {}", seq.len()),
    )?;
    let bag1 = seq
        .get(0..7)
        .ok_or_else(|| String::from("1 巡目の切り出しに失敗"))?;
    let bag2 = seq
        .get(7..14)
        .ok_or_else(|| String::from("2 巡目の切り出しに失敗"))?;
    verify_bag_mask(bag1, "7-Bag 1 巡目")?;
    verify_bag_mask(bag2, "7-Bag 2 巡目")?;

    let a = require_success(
        bin,
        &["--headless", "--seed", "12345", "--script", "2L,C,H,S,R,H"],
        "determinism #1",
    )?;
    let b = require_success(
        bin,
        &["--headless", "--seed", "12345", "--script", "2L,C,H,S,R,H"],
        "determinism #2",
    )?;
    ensure_eq_str(&a, &b, "同一シード・同一スクリプトの完全一致")
}

/// 最小幅 `6x10` で横 1 列 6 マスを埋めて消去し、得点加算・段下げを検証する。
fn test_custom_board_line_clear_and_score(bin: &PathBuf) -> Result<(), String> {
    let seed = find_io_pair_seed(bin)?;
    let out = require_success(
        bin,
        &[
            "--headless",
            "--width",
            "6",
            "--height",
            "10",
            "--seed",
            &seed,
            "--script",
            "5L,H,5R,H",
        ],
        "6x10 line clear",
    )?;
    let rep = parse_report(&out)?;
    ensure_eq_str(field_str(&rep, "size")?, "6x10", "size")?;
    ensure_eq_u64(field_u64(&rep, "lines")?, 1, "6x10 lines cleared")?;
    let score = field_u64(&rep, "score")?;
    ensure_true(score >= 100, &format!("消去スコア不足: {score}"))?;
    ensure_eq_u64(count_filled_cells(&rep.rows) as u64, 6, "段下げ後セル数")
}

fn test_srs_wall_kick(bin: &PathBuf) -> Result<(), String> {
    // I ミノを縦向き(East)にして左壁密着(10L)した状態から右回転(C)すると、
    // SRS I キックにより壁から右へ蹴り出されて横向き(South)へ回転し、
    // 幅 4 マスで床へ着地・固定される。
    let seed = find_non_o_seed(bin, "I")?;
    let out = require_success(
        bin,
        &["--headless", "--seed", &seed, "--script", "C,10L,C,H"],
        "SRS wall kick",
    )?;
    let rep = parse_report(&out)?;
    let bottom_span = piece_span_width_on_bottom(&rep.rows);
    ensure_eq_u64(
        bottom_span as u64,
        4,
        "壁際回転後の I ミノ底面幅が 4 であること",
    )
}

fn test_hold_and_lock_behavior(bin: &PathBuf) -> Result<(), String> {
    let first = draw_kind_at(bin, "9", 0)?;
    let second = draw_kind_at(bin, "9", 1)?;
    let third = draw_kind_at(bin, "9", 2)?;
    let fourth = draw_kind_at(bin, "9", 3)?;

    // 1 回目の S で first が hold に入り、連続 2 回目の S は無視されること。
    let out1 = require_success(
        bin,
        &["--headless", "--seed", "9", "--script", "S,S"],
        "double hold ignored",
    )?;
    let r1 = parse_report(&out1)?;
    ensure_eq_str(field_str(&r1, "hold")?, &first, "連続 S 後の hold")?;
    let next1: Vec<&str> = field_str(&r1, "next")?.split(',').collect();
    ensure_eq_str(
        next1.first().copied().unwrap_or(""),
        &third,
        "連続 S で NextQueue が余分に消費されないこと",
    )?;

    // H で second を固定した後、再び S を押すと third が hold に入り、
    // 保管されていた first が再出現し、NextQueue が余分に消費されないこと。
    let out2 = require_success(
        bin,
        &["--headless", "--seed", "9", "--script", "S,H,S"],
        "hold after lock",
    )?;
    let r2 = parse_report(&out2)?;
    ensure_eq_str(field_str(&r2, "hold")?, &third, "再ホールド後の hold")?;
    let next2: Vec<&str> = field_str(&r2, "next")?.split(',').collect();
    ensure_eq_str(
        next2.first().copied().unwrap_or(""),
        &fourth,
        "2 回目以降のホールドで NextQueue が余分に消費されないこと",
    )?;
    ensure_true(second != first, "7-Bag 先頭 2 個は相異なること")
}

fn test_gravity_and_lock_delay(bin: &PathBuf) -> Result<(), String> {
    let out_start = require_success(
        bin,
        &[
            "--headless",
            "--height",
            "10",
            "--level",
            "15",
            "--seed",
            "42",
            "--script",
            "",
        ],
        "gravity start",
    )?;
    let r_start = parse_report(&out_start)?;
    let out_w0 = require_success(
        bin,
        &[
            "--headless",
            "--height",
            "10",
            "--level",
            "15",
            "--seed",
            "42",
            "--script",
            "1W",
        ],
        "gravity 1W",
    )?;
    let r_w0 = parse_report(&out_w0)?;
    let row_w1 = find_first_occupied_row(&r_w0.rows)
        .ok_or_else(|| String::from("1W 後のミノ行が見つかりません"))?;

    let out_w3 = require_success(
        bin,
        &[
            "--headless",
            "--height",
            "10",
            "--level",
            "15",
            "--seed",
            "42",
            "--script",
            "3W",
        ],
        "gravity 3W",
    )?;
    let r_w3 = parse_report(&out_w3)?;
    let row_w3 = find_first_occupied_row(&r_w3.rows)
        .ok_or_else(|| String::from("3W 後のミノ行が見つかりません"))?;
    ensure_true(
        row_w3 > row_w1,
        &format!("重力落下で下方向へ行番号が増えていません (1W={row_w1}, 3W={row_w3})"),
    )?;
    ensure_eq_str(
        field_str(&r_start, "reason")?,
        "TopOut",
        "空スクリプト自動進行の終了理由",
    )?;

    let out_before_lock = require_success(
        bin,
        &[
            "--headless",
            "--height",
            "10",
            "--level",
            "15",
            "--seed",
            "42",
            "--script",
            "16W",
        ],
        "lock delay before auto lock",
    )?;
    let r_before = parse_report(&out_before_lock)?;
    ensure_eq_u64(
        count_filled_cells(&r_before.rows) as u64,
        4,
        "猶予未満ではまだ 1 個目のみ（未固定）",
    )?;

    let out_after_lock = require_success(
        bin,
        &[
            "--headless",
            "--height",
            "10",
            "--level",
            "15",
            "--seed",
            "42",
            "--script",
            "25W",
        ],
        "lock delay auto locked",
    )?;
    let r_after = parse_report(&out_after_lock)?;
    ensure_eq_u64(
        count_filled_cells(&r_after.rows) as u64,
        8,
        "猶予経過後は自動ロックされて次ミノ出現（合計 8 セル）",
    )
}

fn test_sprint_victory_and_topout(bin: &PathBuf) -> Result<(), String> {
    let seed = find_io_pair_seed(bin)?;

    let win_out = require_success(
        bin,
        &[
            "--headless",
            "--width",
            "6",
            "--height",
            "10",
            "--sprint",
            "1",
            "--seed",
            &seed,
            "--script",
            "5L,H,5R,H,25H",
        ],
        "sprint victory",
    )?;
    let win_rep = parse_report(&win_out)?;
    ensure_eq_str(field_str(&win_rep, "phase")?, "Ended", "sprint phase")?;
    ensure_eq_str(field_str(&win_rep, "reason")?, "Victory", "sprint reason")?;
    ensure_eq_str(field_str(&win_rep, "mode")?, "Sprint", "sprint mode")?;
    ensure_eq_u64(field_u64(&win_rep, "lines")?, 1, "sprint lines")?;

    let top_out = require_success(
        bin,
        &["--headless", "--seed", "42", "--script", "25H"],
        "topout",
    )?;
    let top_rep = parse_report(&top_out)?;
    ensure_eq_str(field_str(&top_rep, "phase")?, "Ended", "topout phase")?;
    ensure_eq_str(field_str(&top_rep, "reason")?, "TopOut", "topout reason")
}

fn test_pause_quit_and_tick_limit(bin: &PathBuf) -> Result<(), String> {
    let pause_out = require_success(
        bin,
        &["--headless", "--seed", "42", "--script", "P,5L,H,10W,P"],
        "pause ignored",
    )?;
    let pause_rep = parse_report(&pause_out)?;
    ensure_eq_u64(field_u64(&pause_rep, "ticks")?, 0, "一時停止中の ticks")?;
    ensure_eq_u64(field_u64(&pause_rep, "score")?, 0, "一時停止中の score")?;

    let quit_out = require_success(
        bin,
        &["--headless", "--seed", "42", "--script", "2W,Q,5W"],
        "user quit",
    )?;
    let quit_rep = parse_report(&quit_out)?;
    ensure_eq_str(field_str(&quit_rep, "reason")?, "UserQuit", "quit reason")?;
    ensure_eq_u64(field_u64(&quit_rep, "ticks")?, 2, "quit ticks")?;

    let limit_out = require_success(
        bin,
        &["--headless", "--seed", "42", "--max-ticks", "12"],
        "tick limit",
    )?;
    let limit_rep = parse_report(&limit_out)?;
    ensure_eq_str(
        field_str(&limit_rep, "reason")?,
        "TickLimitReached",
        "limit reason",
    )?;
    ensure_eq_u64(field_u64(&limit_rep, "ticks")?, 12, "limit ticks")
}

fn e2e_main() -> i32 {
    let bin = match resolve_tetris_binary() {
        Ok(p) => p,
        Err(msg) => {
            Console::write_line(&format!("FAIL: バイナリ解決 -> {msg}"));
            return 1;
        }
    };

    let mut passed = 0usize;
    let mut failed = 0usize;

    run_case(
        "CLI ヘルプ正常終了・異常引数・非 TTY 防御",
        &bin,
        test_help_and_cli_validation,
        &mut passed,
        &mut failed,
    );
    run_case(
        "7-Bag 2 巡一様性とシード決定論",
        &bin,
        test_seven_bag_and_determinism,
        &mut passed,
        &mut failed,
    );
    run_case(
        "最小幅 6x10 盤面での積層・ライン消去・スコア加算",
        &bin,
        test_custom_board_line_clear_and_score,
        &mut passed,
        &mut failed,
    );
    run_case(
        "SRS 壁蹴り回転 (I ミノ左壁密着回転)",
        &bin,
        test_srs_wall_kick,
        &mut passed,
        &mut failed,
    );
    run_case(
        "ホールドと連続ホールド制限",
        &bin,
        test_hold_and_lock_behavior,
        &mut passed,
        &mut failed,
    );
    run_case(
        "重力落下とロックディレイ自動固定",
        &bin,
        test_gravity_and_lock_delay,
        &mut passed,
        &mut failed,
    );
    run_case(
        "Sprint クリア (Victory) と窒息終了 (TopOut)",
        &bin,
        test_sprint_victory_and_topout,
        &mut passed,
        &mut failed,
    );
    run_case(
        "一時停止 (Paused)・中断 (UserQuit)・ティック上限 (TickLimitReached)",
        &bin,
        test_pause_quit_and_tick_limit,
        &mut passed,
        &mut failed,
    );

    audio_tests::run_audio_e2e_cases(&bin, &mut passed, &mut failed);

    Console::write_line(&format!("E2E 集計: PASS={passed}, FAIL={failed}"));
    if failed > 0 { 1 } else { 0 }
}

dotrs::entry!(e2e_main);
