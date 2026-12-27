use alloc::format;
use alloc::string::String;
use dotrs::System::IO::PathBuf;

use crate::{
    HAMILTON_CYCLE_6X6, HAMILTON_LOOPS_SELF_COLLISION, HAMILTON_LOOPS_VICTORY, ensure_eq_str,
    ensure_eq_u64, ensure_true, field_str, field_u64, parse_report, repeat_script, require_failure,
    require_success, run_case,
};

fn test_audio_help_and_cli_validation(bin: &PathBuf) -> Result<(), String> {
    let help = require_success(bin, &["--help"], "audio --help")?;
    for token in ["--mute", "--volume", "--audio-verify", "M:", "-/+:"] {
        ensure_true(
            help.contains(token),
            &format!("--help に音声表記 '{token}' が含まれていません"),
        )?;
    }
    let short_help = require_success(bin, &["-h"], "audio -h")?;
    ensure_true(
        short_help.contains("--audio-verify"),
        "-h に --audio-verify が含まれていません",
    )?;

    for vol in ["0", "80", "100"] {
        let out = require_success(
            bin,
            &[
                "--headless",
                "--width",
                "6",
                "--height",
                "6",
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
        ensure_eq_str(field_str(&rep, "phase")?, "ended", "volume boundary phase")?;
    }

    require_failure(bin, &["--headless", "--volume", "101"], "--volume 101")?;
    require_failure(bin, &["--headless", "--volume", "-1"], "--volume -1")?;
    require_failure(bin, &["--headless", "--volume", "abc"], "--volume abc")?;
    require_failure(bin, &["--headless", "--volume"], "--volume 値欠落")?;
    require_failure(bin, &["--audio-verify"], "--headless 無し --audio-verify")?;
    require_failure(
        bin,
        &["--audio-verify", "--script", "3R"],
        "--headless 無し --audio-verify --script",
    )
}

fn test_headless_backward_compat_without_verify(bin: &PathBuf) -> Result<(), String> {
    let base = require_success(
        bin,
        &[
            "--headless",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--script",
            "3R",
        ],
        "headless baseline",
    )?;
    let with_audio_flags = require_success(
        bin,
        &[
            "--headless",
            "--mute",
            "--volume",
            "40",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--script",
            "3R",
        ],
        "headless with mute/volume without verify",
    )?;
    ensure_eq_str(
        &with_audio_flags,
        &base,
        "--audio-verify 無し時の既存ヘッドレス出力完全一致",
    )?;
    ensure_true(
        !with_audio_flags.contains("audio_"),
        "--audio-verify 無し時に audio_ 行が混入しています",
    )
}

fn test_audio_verify_gameplay_turns_pause_and_speedup(bin: &PathBuf) -> Result<(), String> {
    let mut script = String::from("U,L,D,R,P,P,");
    script.push_str(&repeat_script(HAMILTON_CYCLE_6X6, 2));
    let out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "8",
            "--height",
            "8",
            "--seed",
            "42",
            "--script",
            &script,
        ],
        "audio verify gameplay turns/pause/speedup",
    )?;
    let rep = parse_report(&out)?;
    ensure_eq_str(field_str(&rep, "audio_backend")?, "Memory", "audio_backend")?;
    let cues = field_u64(&rep, "audio_cues")?;
    let frames = field_u64(&rep, "audio_frames")?;
    let nonzero = field_u64(&rep, "audio_nonzero_samples")?;
    let peak_micro = field_u64(&rep, "audio_peak_micro")?;
    ensure_true(cues >= 6, &format!("audio_cues が少なすぎます: {cues}"))?;
    ensure_true(frames > 0, "audio_frames が 0 です")?;
    ensure_true(nonzero > 0, "audio_nonzero_samples が 0 です")?;
    ensure_true(peak_micro > 1_000, "audio_peak_micro が小さすぎます")?;
    ensure_eq_str(
        field_str(&rep, "audio_waveform_ok")?,
        "true",
        "audio_waveform_ok",
    )?;

    // 速度上昇が確実に発生する 5 周実行でも非ゼロ波形が正常出力されることを確認
    let speed_script = repeat_script(HAMILTON_CYCLE_6X6, 4);
    let speed_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--max-ticks",
            "1000",
            "--script",
            &speed_script,
        ],
        "audio verify speedup",
    )?;
    let speed_rep = parse_report(&speed_out)?;
    ensure_true(
        field_u64(&speed_rep, "speed_level")? >= 2,
        "スピードアップが発生していません",
    )?;
    ensure_eq_str(
        field_str(&speed_rep, "audio_waveform_ok")?,
        "true",
        "speedup audio_waveform_ok",
    )
}

fn test_audio_verify_mute_and_zero_volume_exact_silence(bin: &PathBuf) -> Result<(), String> {
    let muted_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--mute",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--wrap",
            "--script",
            "3R,U,L,D",
        ],
        "audio verify mute exact silence",
    )?;
    let mrep = parse_report(&muted_out)?;
    ensure_eq_str(
        field_str(&mrep, "audio_backend")?,
        "Memory",
        "muted backend",
    )?;
    ensure_true(
        field_u64(&mrep, "audio_frames")? > 0,
        "muted audio_frames が 0 です",
    )?;
    ensure_eq_u64(
        field_u64(&mrep, "audio_nonzero_samples")?,
        0,
        "--mute 時は初期音漏れゼロ（非ゼロサンプル 0）であること",
    )?;
    ensure_eq_u64(
        field_u64(&mrep, "audio_peak_micro")?,
        0,
        "--mute 時は peak_micro が 0 であること",
    )?;
    ensure_eq_str(
        field_str(&mrep, "audio_waveform_ok")?,
        "false",
        "--mute audio_waveform_ok",
    )?;

    let zero_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--volume",
            "0",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--wrap",
            "--script",
            "3R,U,L,D",
        ],
        "audio verify volume 0 exact silence",
    )?;
    let zrep = parse_report(&zero_out)?;
    ensure_true(
        field_u64(&zrep, "audio_frames")? > 0,
        "volume 0 audio_frames が 0 です",
    )?;
    ensure_eq_u64(
        field_u64(&zrep, "audio_nonzero_samples")?,
        0,
        "--volume 0 時は初期音漏れゼロ（非ゼロサンプル 0）であること",
    )?;
    ensure_eq_u64(
        field_u64(&zrep, "audio_peak_micro")?,
        0,
        "--volume 0 時は peak_micro が 0 であること",
    )?;
    ensure_eq_str(
        field_str(&zrep, "audio_waveform_ok")?,
        "false",
        "--volume 0 audio_waveform_ok",
    )
}

fn test_audio_verify_volume_level_comparison(bin: &PathBuf) -> Result<(), String> {
    let out_40 = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--volume",
            "40",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--script",
            "3R",
        ],
        "audio verify volume 40",
    )?;
    let out_100 = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--volume",
            "100",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--script",
            "3R",
        ],
        "audio verify volume 100",
    )?;
    let rep_40 = parse_report(&out_40)?;
    let rep_100 = parse_report(&out_100)?;
    let peak_40 = field_u64(&rep_40, "audio_peak_micro")?;
    let peak_100 = field_u64(&rep_100, "audio_peak_micro")?;
    ensure_eq_str(
        field_str(&rep_40, "audio_waveform_ok")?,
        "true",
        "vol 40 waveform_ok",
    )?;
    ensure_eq_str(
        field_str(&rep_100, "audio_waveform_ok")?,
        "true",
        "vol 100 waveform_ok",
    )?;
    ensure_true(
        peak_100 > peak_40,
        &format!("音量 100 のピーク ({peak_100}) が音量 40 ({peak_40}) より大きくありません"),
    )
}

fn test_audio_verify_wrap_and_collisions(bin: &PathBuf) -> Result<(), String> {
    let wrap_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--wrap",
            "--script",
            "3R",
        ],
        "audio verify wrap portal",
    )?;
    let wrap_rep = parse_report(&wrap_out)?;
    ensure_eq_str(
        field_str(&wrap_rep, "reason")?,
        "script_completed",
        "wrap reason",
    )?;
    ensure_eq_str(field_str(&wrap_rep, "wall")?, "wrap", "wrap mode")?;
    ensure_true(
        field_u64(&wrap_rep, "audio_nonzero_samples")? > 0,
        "wrap nonzero samples",
    )?;
    ensure_eq_str(
        field_str(&wrap_rep, "audio_waveform_ok")?,
        "true",
        "wrap waveform_ok",
    )?;

    let wall_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--script",
            "3R",
        ],
        "audio verify wall collision",
    )?;
    let wall_rep = parse_report(&wall_out)?;
    ensure_eq_str(
        field_str(&wall_rep, "reason")?,
        "wall_collision",
        "wall reason",
    )?;
    ensure_true(
        field_u64(&wall_rep, "audio_frames")? >= 3_600,
        "wall collision jingle frames",
    )?;
    ensure_eq_str(
        field_str(&wall_rep, "audio_waveform_ok")?,
        "true",
        "wall waveform_ok",
    )?;

    let mut self_script = repeat_script(HAMILTON_CYCLE_6X6, HAMILTON_LOOPS_SELF_COLLISION);
    self_script.push_str(",U,L,D");
    let self_out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--max-ticks",
            "1000",
            "--script",
            &self_script,
        ],
        "audio verify self collision",
    )?;
    let self_rep = parse_report(&self_out)?;
    ensure_eq_str(
        field_str(&self_rep, "reason")?,
        "self_collision",
        "self reason",
    )?;
    ensure_true(
        field_u64(&self_rep, "audio_frames")? >= 3_600,
        "self collision jingle frames",
    )?;
    ensure_eq_str(
        field_str(&self_rep, "audio_waveform_ok")?,
        "true",
        "self waveform_ok",
    )
}

fn test_audio_verify_victory_and_max_speed(bin: &PathBuf) -> Result<(), String> {
    let script = repeat_script(HAMILTON_CYCLE_6X6, HAMILTON_LOOPS_VICTORY);
    let out = require_success(
        bin,
        &[
            "--headless",
            "--audio-verify",
            "--width",
            "6",
            "--height",
            "6",
            "--seed",
            "42",
            "--max-ticks",
            "2000",
            "--script",
            &script,
        ],
        "audio verify victory and max speed",
    )?;
    let rep = parse_report(&out)?;
    ensure_eq_str(field_str(&rep, "reason")?, "victory", "victory reason")?;
    ensure_eq_u64(field_u64(&rep, "speed_level")?, 10, "max speed level 10")?;
    ensure_eq_u64(field_u64(&rep, "apples")?, 33, "victory apples")?;
    ensure_true(
        field_u64(&rep, "audio_frames")? >= 3_600,
        "victory jingle frames",
    )?;
    ensure_true(
        field_u64(&rep, "audio_nonzero_samples")? > 0,
        "victory nonzero samples",
    )?;
    ensure_eq_str(
        field_str(&rep, "audio_waveform_ok")?,
        "true",
        "victory waveform_ok",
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
        "--audio-verify 無し時の既存ヘッドレス出力完全互換",
        bin,
        test_headless_backward_compat_without_verify,
        passed,
        failed,
    );
    run_case(
        "--audio-verify 4 方向ターン・一時停止・捕食・加速波形検証",
        bin,
        test_audio_verify_gameplay_turns_pause_and_speedup,
        passed,
        failed,
    );
    run_case(
        "--audio-verify --mute / --volume 0 の 32f 暖機完全無音検証",
        bin,
        test_audio_verify_mute_and_zero_volume_exact_silence,
        passed,
        failed,
    );
    run_case(
        "--audio-verify --volume 40 と --volume 100 の出力レベル比較",
        bin,
        test_audio_verify_volume_level_comparison,
        passed,
        failed,
    );
    run_case(
        "--audio-verify 外周ワープ・壁激突・自己衝突イベント波形検証",
        bin,
        test_audio_verify_wrap_and_collisions,
        passed,
        failed,
    );
    run_case(
        "--audio-verify 最高速度 Lv10 到達・全マス制覇 (victory) 波形検証",
        bin,
        test_audio_verify_victory_and_max_speed,
        passed,
        failed,
    );
}
