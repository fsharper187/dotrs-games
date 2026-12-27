use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use dotrs::System::Diagnostics::{ProcessOutput, ProcessStartInfo, Stdio};
use dotrs::System::IO::PathBuf;
use dotrs::System::{Console, Environment};

const BIN_ENV_VAR: &str = "DOTRS_TETRIS_BIN";
const EXE_NAME_WIN: &str = "dotrs-tetris.exe";
const EXE_NAME_UNIX: &str = "dotrs-tetris";
const PANIC_EXIT_CODE: i32 = 101;
const MIN_IO_SEED_SCAN: u64 = 1;
const MAX_IO_SEED_SCAN: u64 = 300;
const CELL_STR_LEN: usize = 2;

pub fn resolve_tetris_binary() -> Result<PathBuf, String> {
    if let Some(val) = Environment::get_var(BIN_ENV_VAR)
        && !val.is_empty()
    {
        return Ok(PathBuf::from(val));
    }
    if let Some(val) = option_env!("CARGO_BIN_EXE_dotrs-tetris")
        && !val.is_empty()
    {
        let p = PathBuf::from(val);
        if p.exists() {
            return Ok(p);
        }
    }
    let exe_name = if Environment::is_windows() {
        EXE_NAME_WIN
    } else {
        EXE_NAME_UNIX
    };
    if let Ok(exe) = Environment::current_exe()
        && let Some(dir) = exe.parent()
    {
        let same_dir = dir.join(exe_name);
        if same_dir.exists() {
            return Ok(same_dir);
        }
        if let Some(parent) = dir.parent() {
            let parent_dir = parent.join(exe_name);
            if parent_dir.exists() {
                return Ok(parent_dir);
            }
        }
    }
    Err(String::from(
        "dotrs-tetris 実行バイナリのパスを解決できませんでした",
    ))
}

pub fn run_tetris(bin: &PathBuf, args: &[&str]) -> Result<ProcessOutput, String> {
    let mut psi = ProcessStartInfo::new(bin.as_str())
        .stdin(Stdio::Null)
        .stdout(Stdio::Piped)
        .stderr(Stdio::Piped)
        .create_no_window(true);
    for arg in args {
        psi = psi.arg(*arg);
    }
    psi.output()
        .map_err(|err| format!("dotrs-tetris の起動に失敗しました: {err}"))
}

pub fn ensure_true(cond: bool, msg: &str) -> Result<(), String> {
    if cond { Ok(()) } else { Err(String::from(msg)) }
}

pub fn ensure_eq_str(actual: &str, expected: &str, label: &str) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "{label}: 不一致 (expected='{expected}', actual='{actual}')"
        ))
    }
}

pub fn ensure_eq_u64(actual: u64, expected: u64, label: &str) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "{label}: 不一致 (expected={expected}, actual={actual})"
        ))
    }
}

pub struct ParsedReport<'a> {
    pub fields: BTreeMap<&'a str, &'a str>,
    pub rows: Vec<&'a str>,
}

pub fn parse_report(stdout: &str) -> Result<ParsedReport<'_>, String> {
    let mut fields = BTreeMap::new();
    let mut rows = Vec::new();
    let mut in_board = false;

    for raw_line in stdout.lines() {
        let line = raw_line.trim_end_matches('\r');
        if !in_board {
            if line == "board:" {
                in_board = true;
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                fields.insert(k, v);
            } else if !line.is_empty() {
                return Err(format!("不正なサマリ行: '{line}'"));
            }
        } else if let Some(inner) = line.strip_prefix("<!").and_then(|s| s.strip_suffix("!>")) {
            if inner.bytes().all(|b| b == b'=') {
                break;
            }
            rows.push(inner);
        }
    }

    ensure_true(!fields.is_empty(), "ヘッドレスサマリが空です")?;
    ensure_true(!rows.is_empty(), "盤面行が取得できませんでした")?;
    Ok(ParsedReport { fields, rows })
}

pub fn field_str<'a>(report: &'a ParsedReport<'a>, key: &str) -> Result<&'a str, String> {
    report
        .fields
        .get(key)
        .copied()
        .ok_or_else(|| format!("出力にキー '{key}' がありません"))
}

pub fn field_u64(report: &ParsedReport<'_>, key: &str) -> Result<u64, String> {
    let raw = field_str(report, key)?;
    raw.parse::<u64>()
        .map_err(|_| format!("キー '{key}' の数値解析失敗: '{raw}'"))
}

pub fn require_success(bin: &PathBuf, args: &[&str], ctx: &str) -> Result<String, String> {
    let out = run_tetris(bin, args)?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if out.exit_code() != 0 {
        return Err(format!(
            "{ctx}: 非 0 終了 (code={})\nstdout: {}\nstderr: {}",
            out.exit_code(),
            stdout.trim(),
            stderr.trim()
        ));
    }
    Ok(String::from(stdout.as_ref()))
}

pub fn require_failure(bin: &PathBuf, args: &[&str], ctx: &str) -> Result<(), String> {
    let out = run_tetris(bin, args)?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    if out.exit_code() == 0 {
        return Err(format!("{ctx}: 異常入力で終了コード 0 が返りました"));
    }
    if out.exit_code() == PANIC_EXIT_CODE {
        return Err(format!(
            "{ctx}: パニック終了 (code={PANIC_EXIT_CODE}) が発生しました"
        ));
    }
    ensure_true(
        !stderr.trim().is_empty(),
        &format!("{ctx}: stderr が空です"),
    )
}

pub fn board_cell_tag(row: &str, col: usize) -> Option<&str> {
    let start = col.checked_mul(CELL_STR_LEN)?;
    let end = start.checked_add(CELL_STR_LEN)?;
    row.get(start..end)
}

pub fn find_first_occupied_row(rows: &[&str]) -> Option<usize> {
    for (idx, row) in rows.iter().enumerate() {
        let mut col = 0usize;
        while let Some(cell) = board_cell_tag(row, col) {
            if matches!(cell, "II" | "OO" | "TT" | "SS" | "ZZ" | "JJ" | "LL") {
                return Some(idx);
            }
            col = col.saturating_add(1);
        }
    }
    None
}

pub fn find_bottom_occupied_cols(rows: &[&str]) -> Vec<usize> {
    let mut cols = Vec::new();
    let Some(bottom) = rows.last() else {
        return cols;
    };
    let mut col = 0usize;
    while let Some(cell) = board_cell_tag(bottom, col) {
        if matches!(cell, "II" | "OO" | "TT" | "SS" | "ZZ" | "JJ" | "LL") {
            cols.push(col);
        }
        col = col.saturating_add(1);
    }
    cols
}

pub fn count_filled_cells(rows: &[&str]) -> usize {
    let mut total = 0usize;
    for row in rows {
        let mut col = 0usize;
        while let Some(cell) = board_cell_tag(row, col) {
            if matches!(cell, "II" | "OO" | "TT" | "SS" | "ZZ" | "JJ" | "LL") {
                total = total.saturating_add(1);
            }
            col = col.saturating_add(1);
        }
    }
    total
}

pub fn piece_span_width_on_bottom(rows: &[&str]) -> usize {
    let cols = find_bottom_occupied_cols(rows);
    let (Some(&min_c), Some(&max_c)) = (cols.first(), cols.last()) else {
        return 0;
    };
    max_c.saturating_sub(min_c).saturating_add(1)
}

/// `k` 回ハードドロップ後に `S`（ホールド）して出現順 `k` 番目のミノ識別子を返す。
pub fn draw_kind_at(bin: &PathBuf, seed: &str, index: usize) -> Result<String, String> {
    let mut script = String::new();
    for step in 0..index {
        match step % 3 {
            0 => script.push_str("5L,H,"),
            1 => script.push_str("5R,H,"),
            _ => script.push_str("H,"),
        }
    }
    script.push('S');
    let out = require_success(
        bin,
        &["--headless", "--seed", seed, "--script", &script],
        "draw kind",
    )?;
    let rep = parse_report(&out)?;
    Ok(String::from(field_str(&rep, "hold")?))
}

pub fn find_io_pair_seed(bin: &PathBuf) -> Result<String, String> {
    for candidate in MIN_IO_SEED_SCAN..=MAX_IO_SEED_SCAN {
        let s = format!("{candidate}");
        let k0 = draw_kind_at(bin, &s, 0)?;
        if k0 != "I" {
            continue;
        }
        let k1 = draw_kind_at(bin, &s, 1)?;
        if k1 == "O" {
            return Ok(s);
        }
    }
    Err(String::from("I+O 開始シードが見つかりませんでした"))
}

pub fn find_non_o_seed(bin: &PathBuf, target: &str) -> Result<String, String> {
    for candidate in MIN_IO_SEED_SCAN..=MAX_IO_SEED_SCAN {
        let s = format!("{candidate}");
        let out = require_success(
            bin,
            &["--headless", "--seed", &s, "--script", "S"],
            "find seed",
        )?;
        let rep = parse_report(&out)?;
        if field_str(&rep, "hold")? == target {
            return Ok(s);
        }
    }
    Err(format!(
        "初期ミノ '{target}' のシードが見つかりませんでした"
    ))
}

pub fn run_case(
    name: &str,
    bin: &PathBuf,
    f: fn(&PathBuf) -> Result<(), String>,
    passed: &mut usize,
    failed: &mut usize,
) {
    match f(bin) {
        Ok(()) => {
            *passed = passed.saturating_add(1);
            Console::write_line(&format!("PASS: {name}"));
        }
        Err(msg) => {
            *failed = failed.saturating_add(1);
            Console::write_line(&format!("FAIL: {name} -> {msg}"));
        }
    }
}
