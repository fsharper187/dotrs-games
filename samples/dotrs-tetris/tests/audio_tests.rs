use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use dotrs::System::IO::PathBuf;

use crate::support::{
    draw_kind_at, ensure_eq_str, ensure_eq_u64, ensure_true, field_str, field_u64,
    find_io_pair_seed, parse_report, require_failure, require_success, run_case,
};

const QUAD_SEED_SCAN_MIN: u64 = 1;
const QUAD_SEED_SCAN_MAX: u64 = 200;
const FIRST_BAG_LEN: usize = 7;
const TWO_BAGS_LEN: usize = 14;

#[derive(Clone, Copy)]
struct QuadBuildState {
    o_done: bool,
    l_done: bool,
    s_done: bool,
    j_done: bool,
    i_done: bool,
}

impl QuadBuildState {
    const fn new() -> Self {
        Self {
            o_done: false,
            l_done: false,
            s_done: false,
            j_done: false,
            i_done: false,
        }
    }

    const fn all_done(self) -> bool {
        self.o_done && self.l_done && self.s_done && self.j_done && self.i_done
    }

    fn try_place_cmd(&mut self, kind: &str) -> Option<&'static str> {
        match kind {
            "O" if !self.o_done => {
                self.o_done = true;
                Some("2L,H,")
            }
            "L" if !self.l_done => {
                self.l_done = true;
                Some("R,H,")
            }
            "S" if self.l_done && !self.s_done => {
                self.s_done = true;
                Some("R,H,")
            }
            "J" if self.o_done && self.s_done && !self.j_done => {
                self.j_done = true;
                Some("L,H,")
            }
            "I" if self.j_done && self.s_done && !self.i_done => {
                self.i_done = true;
                Some("H,")
            }
            _ => None,
        }
    }
}

fn fetch_first_five_kinds(bin: &PathBuf, seed: &str) -> Result<Vec<String>, String> {
    let out_s = require_success(
        bin,
        &[
            "--headless",
            "--width",
            "6",
            "--height",
            "24",
            "--seed",
            seed,
            "--script",
            "S",
        ],
        "fetch p0,p2,p3,p4",
    )?;
    let rep_s = parse_report(&out_s)?;
    let p0 = String::from(field_str(&rep_s, "hold")?);
    let mut next_s = field_str(&rep_s, "next")?.split(',');
    let p2 = String::from(next_s.next().unwrap_or(""));
    let p3 = String::from(next_s.next().unwrap_or(""));
    let p4 = String::from(next_s.next().unwrap_or(""));

    let out_q = require_success(
        bin,
        &[
            "--headless",
            "--width",
            "6",
            "--height",
            "24",
            "--seed",
            seed,
            "--script",
            "Q",
        ],
        "fetch p1",
    )?;
    let rep_q = parse_report(&out_q)?;
    let p1 = String::from(field_str(&rep_q, "next")?.split(',').next().unwrap_or(""));

    let mut seq = Vec::with_capacity(5);
    seq.push(p0);
    seq.push(p1);
    seq.push(p2);
    seq.push(p3);
    seq.push(p4);
    Ok(seq)
}

fn is_quad_base_kind(kind: &str) -> bool {
    matches!(kind, "O" | "L" | "S" | "J" | "I")
}

fn try_build_quad_script_from_seq(seq: &[String]) -> Option<String> {
    let mut st = QuadBuildState::new();
    let mut script = String::new();
    let mut held: Option<&str> = None;
    let mut can_hold = true;
    let mut sent_hold_reject = false;
    let first = seq.first()?;
    let mut active: &str = first.as_str();
    let mut idx = 1usize;

    while !st.all_done() {
        if can_hold
            && let Some(h) = held
            && let Some(cmd) = st.try_place_cmd(h)
        {
            if !sent_hold_reject {
                script.push_str("S,S,");
                sent_hold_reject = true;
            } else {
                script.push_str("S,");
            }
            script.push_str(cmd);
            held = Some(active);
            can_hold = true;
            let next = seq.get(idx)?;
            active = next.as_str();
            idx = idx.saturating_add(1);
            continue;
        }

        if let Some(cmd) = st.try_place_cmd(active) {
            script.push_str(cmd);
            can_hold = true;
            let next = seq.get(idx)?;
            active = next.as_str();
            idx = idx.saturating_add(1);
            continue;
        }

        if can_hold {
            if !sent_hold_reject {
                script.push_str("S,S,");
                sent_hold_reject = true;
            } else {
                script.push_str("S,");
            }
            can_hold = false;
            if let Some(prev_h) = held {
                held = Some(active);
                active = prev_h;
            } else {
                held = Some(active);
                let next = seq.get(idx)?;
                active = next.as_str();
                idx = idx.saturating_add(1);
            }
            continue;
        }

        return None;
    }

    while idx <= TWO_BAGS_LEN {
        if active == "I" && idx > FIRST_BAG_LEN {
            script.push_str("C,5R,D,P,P,H,Q");
            return Some(script);
        }
        if can_hold
            && let Some(h) = held
            && h == "I"
            && idx > FIRST_BAG_LEN
        {
            script.push_str("S,C,5R,D,P,P,H,Q");
            return Some(script);
        }
        script.push_str("L,H,");
        can_hold = true;
        let next = seq.get(idx)?;
        active = next.as_str();
        idx = idx.saturating_add(1);
    }

    None
}

fn find_quad_seed_and_script(bin: &PathBuf) -> Result<(String, String), String> {
    for candidate in QUAD_SEED_SCAN_MIN..=QUAD_SEED_SCAN_MAX {
        let seed = format!("{candidate}");
        let mut seq = fetch_first_five_kinds(bin, &seed)?;
        if !seq.iter().all(|k| is_quad_base_kind(k.as_str())) {
            continue;
        }
        for i in seq.len()..TWO_BAGS_LEN {
            seq.push(draw_kind_at(bin, &seed, i)?);
        }
        if let Some(script) = try_build_quad_script_from_seq(&seq) {
            return Ok((seed, script));
        }
    }
    Err(String::from(
        "4 列同時消去 (Quad) 検証用シードが見つかりませんでした",
    ))
}

fn test_audio_help_and_cli_validation(bin: &PathBuf) -> Result<(), String> {
    let help = require_success(bin, &["--help"], "audio --help")?;
    for token in ["--mute", "--volume", "--audio-verify", "M:", "-/+:"] {
        ensure_true(
            help.contains(token),
            &format!("--help に音声関連表記 '{token}' が含まれていません"),
        )?;
    }

    // 正常境界値（0 / 80 / 100）
    for vol in ["0", "80", "100"] {
        let out = require_success(
            bin,
            &[
                "--headless",
                "--seed",
                "42",
                "--volume",
                vol,
                "--script",
                "W",
            ],
            "valid --volume",
        )?;
        let rep = parse_report(&out)?;
        ensure_eq_str(field_str(&rep, "phase")?, "Ended", "volume boundary phase")?;
    }

    // 異常系
    require_failure(bin, &["--headless", "--volume", "101"], "--volume 101")?;
    require_failure(bin, &["--headless", "--volume", "-1"], "--volume 負値")?;
    require_failure(bin, &["--headless", "--volume", "abc"], "--volume 非数値")?;
    require_failure(bin, &["--headless", "--volume"], "--volume 値欠落")?;
    require_failure(
        bin,
        &["--audio-verify"],
        "--headless なしでの --audio-verify",
    )
}

fn test_headless_backward_compat_without_verify(bin: &PathBuf) -> Result<(), String> {
    let base = require_success(
        bin,
        &["--headless", "--seed", "42", "--script", "2L,C,H,S,R,H"],
        "headless baseline",
    )?;
    let with_audio_flags = require_success(
        bin,
        &[
            "--headless",
            "--mute",
            "--volume",
            "40",
            "--seed",
            "42",
            "--script",
            "2L,C,H,S,R,H",
        ],
        "headless with mute/volume without verify",
    )?;
    ensure_eq_str(
        &with_audio_flags,
        &base,
        "--audio-verify なし時の既存出力完全一致",
    )?;
    ensure_true(
        !with_audio_flags.contains("audio_"),
        "--audio-verify なし時に audio_* 行が混入しています",
    )
}

fn test_audio_verify_gameplay_cues_and_mute(bin: &PathBuf) -> Result<(), String> {
    // 移動・回転・ソフトドロップ・ハードドロップ・ホールド成功＆拒否・ポーズ／再開・4 列消去 (Quad) を含む実行
    let (seed, script) = find_quad_seed_and_script(bin)?;
    let out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "24",
            "--seed",
            &seed,
            "--script",
            &script,
        ],
        "audio verify quad gameplay",
    )?;
    let rep = parse_report(&out)?;
    ensure_eq_u64(field_u64(&rep, "lines")?, 4, "4 列同時消去 lines")?;
    ensure_eq_str(
        field_str(&rep, "b2b")?,
        "Active",
        "Quad による B2B Active 遷移",
    )?;
    ensure_eq_str(field_str(&rep, "audio_backend")?, "Memory", "audio_backend")?;
    let cues = field_u64(&rep, "audio_cues")?;
    let frames = field_u64(&rep, "audio_frames")?;
    ensure_true(cues >= 10, "audio_cues が少なすぎます")?;
    ensure_true(frames > 0, "audio_frames が 0 です")?;
    ensure_eq_str(
        field_str(&rep, "audio_waveform_ok")?,
        "true",
        "audio_waveform_ok",
    )?;

    // --mute 指定時はマスター無音化されること
    let muted = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--mute",
            "--seed",
            "42",
            "--script",
            "L,C,D,H",
        ],
        "audio verify muted",
    )?;
    let mrep = parse_report(&muted)?;
    ensure_eq_str(
        field_str(&mrep, "audio_backend")?,
        "Memory",
        "muted backend",
    )?;
    ensure_eq_str(
        field_str(&mrep, "audio_waveform_ok")?,
        "false",
        "ミュート時は無音波形となること",
    )
}

fn test_audio_verify_victory_and_topout_jingles(bin: &PathBuf) -> Result<(), String> {
    let seed = find_io_pair_seed(bin)?;

    // Sprint 1 ライン達成による Victory ファンファーレ発火
    let win_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "10",
            "--sprint",
            "1",
            "--seed",
            &seed,
            "--script",
            "5L,H,5R,H",
        ],
        "audio verify victory",
    )?;
    let win_rep = parse_report(&win_out)?;
    ensure_eq_str(field_str(&win_rep, "reason")?, "Victory", "victory reason")?;
    ensure_eq_u64(field_u64(&win_rep, "lines")?, 1, "victory lines")?;
    ensure_eq_str(
        field_str(&win_rep, "audio_backend")?,
        "Memory",
        "victory audio_backend",
    )?;
    ensure_eq_str(
        field_str(&win_rep, "audio_waveform_ok")?,
        "true",
        "victory audio_waveform_ok",
    )?;
    let win_frames = field_u64(&win_rep, "audio_frames")?;
    ensure_true(win_frames >= 2_400, "Victory ジングル追加フレーム不足")?;

    // 高速ハードドロップ積み上げによる DangerState::Critical 通過＋TopOut ジングル発火
    let top_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--seed",
            "42",
            "--script",
            "25H",
        ],
        "audio verify topout",
    )?;
    let top_rep = parse_report(&top_out)?;
    ensure_eq_str(field_str(&top_rep, "reason")?, "TopOut", "topout reason")?;
    ensure_eq_str(
        field_str(&top_rep, "audio_backend")?,
        "Memory",
        "topout audio_backend",
    )?;
    ensure_eq_str(
        field_str(&top_rep, "audio_waveform_ok")?,
        "true",
        "topout audio_waveform_ok",
    )?;
    let top_frames = field_u64(&top_rep, "audio_frames")?;
    ensure_true(top_frames >= 2_400, "TopOut ジングル追加フレーム不足")
}

fn test_audio_verify_zero_volume_silence(bin: &PathBuf) -> Result<(), String> {
    let out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--volume",
            "0",
            "--seed",
            "42",
            "--script",
            "L,R,C,H",
        ],
        "audio verify volume 0",
    )?;
    let rep = parse_report(&out)?;
    ensure_eq_str(field_str(&rep, "audio_backend")?, "Memory", "vol 0 backend")?;
    ensure_eq_str(
        field_str(&rep, "audio_waveform_ok")?,
        "false",
        "--volume 0 時は無音波形となること",
    )
}

pub fn run_audio_e2e_cases(bin: &PathBuf, passed: &mut usize, failed: &mut usize) {
    run_case(
        "音声 CLI ヘルプ・--volume 境界値・異常系拒否",
        bin,
        test_audio_help_and_cli_validation,
        passed,
        failed,
    );
    run_case(
        "--audio-verify なし時の既存ヘッドレス出力完全互換",
        bin,
        test_headless_backward_compat_without_verify,
        passed,
        failed,
    );
    run_case(
        "--audio-verify 操作 SE・4 列消去 (Quad)・MML 波形出力とミュート制御",
        bin,
        test_audio_verify_gameplay_cues_and_mute,
        passed,
        failed,
    );
    run_case(
        "--audio-verify Victory ファンファーレと TopOut ジングル波形検証",
        bin,
        test_audio_verify_victory_and_topout_jingles,
        passed,
        failed,
    );
    run_case(
        "--audio-verify --volume 0 無音化検証",
        bin,
        test_audio_verify_zero_volume_silence,
        passed,
        failed,
    );
}
