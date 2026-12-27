use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use dotrs::System::Console;
use dotrs::System::Diagnostics::{ProcessStartInfo, Stdio};
use dotrs::System::Environment;
use dotrs::System::IO::{Directory, File, Path, PathBuf, WalkOptions};

use crate::LinkAuditPolicy;

const MAX_RS_LINES: usize = 800;
const FORBIDDEN_LINK_TOKENS: [&str; 8] = [
    "ws2_32",
    "secur32",
    "crypt32",
    "ncrypt",
    "libssl",
    "libcrypto",
    "libpulse",
    "libasound",
];
const WIN_ALLOWED_KERNEL32: &str = "kernel32.dll";
const WIN_ALLOWED_OLE32: &str = "ole32.dll";
const LINUX_ALLOWED_GLIBC: &str = "libc.so.6";
const LINUX_ALLOWED_MUSL_PREFIX: &str = "libc.musl-";
const LINUX_ALLOWED_LD_LINUX_PREFIX: &str = "ld-linux";
const LINUX_ALLOWED_LD_MUSL_PREFIX: &str = "ld-musl";

// 自己ヒット回避のため検査パターンをバイト列で保持する
const BANNED_WORD_ASCII: &[u8] = &[0x6f, 0x72, 0x61, 0x63, 0x6c, 0x65];
const BANNED_WORD_KATA: &[u8] = &[
    0xe3, 0x82, 0xaa, 0xe3, 0x83, 0xa9, 0xe3, 0x82, 0xaf, 0xe3, 0x83, 0xab,
];
const PAT_UNWRAP: &[u8] = &[0x75, 0x6e, 0x77, 0x72, 0x61, 0x70, 0x28];
const PAT_EXPECT: &[u8] = &[0x65, 0x78, 0x70, 0x65, 0x63, 0x74, 0x28];
const PAT_PANIC: &[u8] = &[0x70, 0x61, 0x6e, 0x69, 0x63, 0x21];
const PAT_TODO: &[u8] = &[0x74, 0x6f, 0x64, 0x6f, 0x21];
const PAT_UNIMPL: &[u8] = &[
    0x75, 0x6e, 0x69, 0x6d, 0x70, 0x6c, 0x65, 0x6d, 0x65, 0x6e, 0x74, 0x65, 0x64, 0x21,
];
const PAT_UNREACH: &[u8] = &[
    0x75, 0x6e, 0x72, 0x65, 0x61, 0x63, 0x68, 0x61, 0x62, 0x6c, 0x65, 0x21,
];
const PAT_ASSERT: &[u8] = &[0x61, 0x73, 0x73, 0x65, 0x72, 0x74, 0x21];
const PAT_ASSERT_EQ: &[u8] = &[0x61, 0x73, 0x73, 0x65, 0x72, 0x74, 0x5f, 0x65, 0x71, 0x21];
const PAT_ASSERT_NE: &[u8] = &[0x61, 0x73, 0x73, 0x65, 0x72, 0x74, 0x5f, 0x6e, 0x65, 0x21];
const PAT_SPLIT_AT: &[u8] = &[0x73, 0x70, 0x6c, 0x69, 0x74, 0x5f, 0x61, 0x74];
const PAT_FORBID_UNSAFE: &[u8] = b"#![forbid(unsafe_code)]";
const PAT_UNSAFE_WORD: &[u8] = &[0x75, 0x6e, 0x73, 0x61, 0x66, 0x65];
const PAT_WIN_USERS: &[u8] = &[0x63, 0x3a, 0x5c, 0x75, 0x73, 0x65, 0x72, 0x73];
const PAT_WIN_USERS_SLASH: &[u8] = &[0x63, 0x3a, 0x2f, 0x75, 0x73, 0x65, 0x72, 0x73];
const PAT_WSL_USERS: &[u8] = &[
    0x2f, 0x6d, 0x6e, 0x74, 0x2f, 0x63, 0x2f, 0x75, 0x73, 0x65, 0x72, 0x73,
];
const PAT_CFG_WINDOWS: &[u8] = &[
    0x63, 0x66, 0x67, 0x28, 0x77, 0x69, 0x6e, 0x64, 0x6f, 0x77, 0x73,
];
const PAT_CFG_UNIX: &[u8] = &[0x63, 0x66, 0x67, 0x28, 0x75, 0x6e, 0x69, 0x78];
const PAT_CFG_TARGET_OS: &[u8] = &[
    0x63, 0x66, 0x67, 0x28, 0x74, 0x61, 0x72, 0x67, 0x65, 0x74, 0x5f, 0x6f, 0x73,
];
const PAT_CFG_TARGET_FAM: &[u8] = &[
    0x63, 0x66, 0x67, 0x28, 0x74, 0x61, 0x72, 0x67, 0x65, 0x74, 0x5f, 0x66, 0x61, 0x6d, 0x69, 0x6c,
    0x79,
];
const PAT_NEW_FN: &[u8] = &[0x66, 0x6e, 0x20, 0x6e, 0x65, 0x77];
const PAT_RESULT_RET: &[u8] = &[0x2d, 0x3e, 0x20, 0x52, 0x65, 0x73, 0x75, 0x6c, 0x74];
const NEW_SIG_SCAN_LEN: usize = 180;

const FORBIDDEN_PANIC_LIST: &[(&str, &[u8])] = &[
    ("panic-token-1", PAT_UNWRAP),
    ("panic-token-2", PAT_EXPECT),
    ("panic-token-3", PAT_PANIC),
    ("panic-token-4", PAT_TODO),
    ("panic-token-5", PAT_UNIMPL),
    ("panic-token-6", PAT_UNREACH),
    ("panic-token-7", PAT_ASSERT),
    ("panic-token-8", PAT_ASSERT_EQ),
    ("panic-token-9", PAT_ASSERT_NE),
    ("split-token", PAT_SPLIT_AT),
];

const FORBIDDEN_OS_CFG_LIST: &[(&str, &[u8])] = &[
    ("os-cfg-windows", PAT_CFG_WINDOWS),
    ("os-cfg-unix", PAT_CFG_UNIX),
    ("os-cfg-target-os", PAT_CFG_TARGET_OS),
    ("os-cfg-target-family", PAT_CFG_TARGET_FAM),
];

const REQUIRED_FORBID_ROOTS: [&str; 3] = [
    "tools/runner/src/main.rs",
    "samples/dotrs-tetris/src/main.rs",
    "samples/dotrs-tetris/tests/main.rs",
];

/// ソースコード機械品質監査の集計結果。
pub struct SourceAuditSummary {
    pub rs_files: Vec<(String, usize)>,
    pub max_rs_path: String,
    pub max_rs_lines: usize,
    pub total_files_checked: usize,
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > haystack.len() {
        return false;
    }
    let limit = haystack.len().saturating_sub(needle.len());
    let mut start = 0usize;
    while start <= limit {
        let end = start.saturating_add(needle.len());
        if haystack.get(start..end) == Some(needle) {
            return true;
        }
        start = start.saturating_add(1);
    }
    false
}

fn contains_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > haystack.len() {
        return false;
    }
    let limit = haystack.len().saturating_sub(needle.len());
    let mut start = 0usize;
    while start <= limit {
        let end = start.saturating_add(needle.len());
        if let Some(sub) = haystack.get(start..end)
            && sub.eq_ignore_ascii_case(needle)
        {
            return true;
        }
        start = start.saturating_add(1);
    }
    false
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn contains_word_bytes(haystack: &[u8], word: &[u8]) -> bool {
    if word.is_empty() || word.len() > haystack.len() {
        return false;
    }
    let limit = haystack.len().saturating_sub(word.len());
    let mut i = 0usize;
    while i <= limit {
        let end = i.saturating_add(word.len());
        if haystack.get(i..end) == Some(word) {
            let prev_ok = i == 0
                || haystack
                    .get(i.saturating_sub(1))
                    .map(|&b| !is_ident_byte(b))
                    .unwrap_or(true);
            let next_ok = haystack
                .get(end)
                .map(|&b| !is_ident_byte(b))
                .unwrap_or(true);
            if prev_ok && next_ok {
                return true;
            }
        }
        i = i.saturating_add(1);
    }
    false
}

fn check_forbidden_and_allowed_libs(
    label: &str,
    bin_name: &str,
    libs: &[String],
    _policy: LinkAuditPolicy,
    is_windows: bool,
) -> Result<(), String> {
    if libs.is_empty() {
        return Err(format!(
            "[{label}] {bin_name}: インポート／NEEDED ライブラリが 1 件も検出されませんでした"
        ));
    }

    let mut violations: Vec<String> = Vec::new();
    for lib in libs {
        for &token in &FORBIDDEN_LINK_TOKENS {
            if contains_ascii_ci(lib.as_bytes(), token.as_bytes()) {
                violations.push(format!("{lib} (一致トークン: {token})"));
                break;
            }
        }
    }

    Console::write_line(&format!(
        "[{label}] {bin_name} インポート一覧 ({} 件): {}",
        libs.len(),
        libs.join(", ")
    ));

    if !violations.is_empty() {
        return Err(format!(
            "[{label}] {bin_name}: 禁止 8 ライブラリのリンクが検出されました: {}",
            violations.join(", ")
        ));
    }

    if is_windows {
        let mut unexpected: Vec<String> = Vec::new();
        let mut has_ole32 = false;
        for lib in libs {
            if lib.eq_ignore_ascii_case(WIN_ALLOWED_OLE32) {
                has_ole32 = true;
            } else if !lib.eq_ignore_ascii_case(WIN_ALLOWED_KERNEL32) {
                unexpected.push(lib.clone());
            }
        }
        if !unexpected.is_empty() {
            return Err(format!(
                "[{label}] {bin_name}: 許可外 Windows DLL インポートが検出されました: {}",
                unexpected.join(", ")
            ));
        }
        if !has_ole32 {
            return Err(format!(
                "[{label}] {bin_name}: WASAPI COM 用の ole32.dll インポートが見つかりません"
            ));
        }
        Console::write_line(&format!(
            "[{label}] [PASS] Windows DLL 許可監査: KERNEL32.dll / ole32.dll のみ"
        ));
    } else {
        let mut unexpected: Vec<String> = Vec::new();
        for lib in libs {
            let allowed = lib == LINUX_ALLOWED_GLIBC
                || lib.starts_with(LINUX_ALLOWED_MUSL_PREFIX)
                || lib.starts_with(LINUX_ALLOWED_LD_LINUX_PREFIX)
                || lib.starts_with(LINUX_ALLOWED_LD_MUSL_PREFIX);
            if !allowed {
                unexpected.push(lib.clone());
            }
        }
        if !unexpected.is_empty() {
            return Err(format!(
                "[{label}] {bin_name}: 許可外 Linux NEEDED ライブラリが検出されました: {}",
                unexpected.join(", ")
            ));
        }
        Console::write_line(&format!(
            "[{label}] [PASS] Linux NEEDED 許可監査: 標準 libc（および動的ローダ）のみ"
        ));
    }

    Console::write_line(&format!(
        "[{label}] [PASS] Native Link Audit: 禁止 8 ライブラリ 0 件"
    ));
    Ok(())
}

fn resolve_llvm_readobj() -> String {
    if let Ok(out) = ProcessStartInfo::new("rustc")
        .arg("--print")
        .arg("sysroot")
        .stdin(Stdio::Null)
        .stdout(Stdio::Piped)
        .stderr(Stdio::Piped)
        .create_no_window(true)
        .output()
        && out.success()
    {
        let sysroot = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !sysroot.is_empty() {
            let candidate = PathBuf::from(sysroot)
                .join("lib")
                .join("rustlib")
                .join("x86_64-pc-windows-msvc")
                .join("bin")
                .join("llvm-readobj.exe");
            if File::exists(&candidate) {
                return candidate.into_string();
            }
        }
    }
    String::from("llvm-readobj.exe")
}

/// `llvm-readobj --coff-imports` の出力テキストから DLL 名一覧を抽出します。
pub fn parse_coff_imports(output: &str) -> Vec<String> {
    let mut libs: Vec<String> = Vec::new();
    let mut in_import_block = false;
    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line == "Import {" || line == "DelayImport {" {
            in_import_block = true;
            continue;
        }
        if in_import_block && line == "}" {
            in_import_block = false;
            continue;
        }
        if in_import_block && let Some(rest) = line.strip_prefix("Name:") {
            let name = rest.trim();
            if !name.is_empty() && !libs.iter().any(|existing| existing == name) {
                libs.push(String::from(name));
            }
        }
    }
    libs
}

/// `readelf -d` の出力テキストから `(NEEDED)` 共有ライブラリ名一覧を抽出します。
pub fn parse_readelf_needed(output: &str) -> Vec<String> {
    let mut libs: Vec<String> = Vec::new();
    for raw_line in output.lines() {
        if !raw_line.contains("(NEEDED)") {
            continue;
        }
        let Some(open_idx) = raw_line.rfind('[') else {
            continue;
        };
        let Some(close_idx) = raw_line.rfind(']') else {
            continue;
        };
        let start = open_idx.saturating_add(1);
        if start < close_idx
            && let Some(name) = raw_line.get(start..close_idx)
        {
            let trimmed = name.trim();
            if !trimmed.is_empty() && !libs.iter().any(|existing| existing == trimmed) {
                libs.push(String::from(trimmed));
            }
        }
    }
    libs
}

/// Windows PE 実行ファイルのインポート DLL を監査します。
pub fn audit_windows_pe(
    label: &str,
    bin_name: &str,
    bin_path: &PathBuf,
    policy: LinkAuditPolicy,
) -> Result<Vec<String>, String> {
    let tool = resolve_llvm_readobj();
    let out = ProcessStartInfo::new(&tool)
        .arg("--coff-imports")
        .arg(bin_path.as_str())
        .stdin(Stdio::Null)
        .stdout(Stdio::Piped)
        .stderr(Stdio::Piped)
        .create_no_window(true)
        .output()
        .map_err(|e| format!("[{label}] {tool} の起動に失敗しました: {e}"))?;

    if !out.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "[{label}] {tool} --coff-imports が失敗しました (code={}): {}",
            out.exit_code(),
            stderr.trim()
        ));
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let libs = parse_coff_imports(&stdout);
    check_forbidden_and_allowed_libs(label, bin_name, &libs, policy, true)?;
    Ok(libs)
}

/// `readelf -d` 出力を解析して Linux ELF バイナリの動的リンクを監査します。
pub fn audit_readelf_output(
    label: &str,
    bin_name: &str,
    stdout: &str,
    policy: LinkAuditPolicy,
) -> Result<Vec<String>, String> {
    let libs = parse_readelf_needed(stdout);
    check_forbidden_and_allowed_libs(label, bin_name, &libs, policy, false)?;
    Ok(libs)
}

/// ホスト Linux 環境で直接 `readelf -d` を実行して ELF バイナリを監査します。
pub fn audit_linux_elf_local(
    label: &str,
    bin_name: &str,
    bin_path: &PathBuf,
    policy: LinkAuditPolicy,
) -> Result<Vec<String>, String> {
    let out = ProcessStartInfo::new("readelf")
        .arg("-d")
        .arg(bin_path.as_str())
        .env("LC_ALL", "C")
        .stdin(Stdio::Null)
        .stdout(Stdio::Piped)
        .stderr(Stdio::Piped)
        .output()
        .map_err(|e| format!("[{label}] readelf の起動に失敗しました: {e}"))?;

    if !out.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "[{label}] readelf -d が失敗しました (code={}): {}",
            out.exit_code(),
            stderr.trim()
        ));
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    audit_readelf_output(label, bin_name, &stdout, policy)
}

fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    text.lines().count()
}

fn normalize_rel_path(repo_root: Path<'_>, full_path: Path<'_>) -> String {
    let root_norm = repo_root.as_str().replace('\\', "/");
    let full_norm = full_path.as_str().replace('\\', "/");
    let trimmed = root_norm.trim_end_matches('/');
    if let Some(rest) = full_norm.strip_prefix(trimmed) {
        return String::from(rest.trim_start_matches('/'));
    }
    full_norm
}

fn should_skip_rel(rel: &str) -> bool {
    rel.split('/').any(|seg| seg == ".git" || seg == "target")
}

fn is_license_file(rel: &str) -> bool {
    rel.starts_with("LICENSE")
}

fn has_email_like_token(text: &str) -> bool {
    for tok in text.split_whitespace() {
        let trimmed = tok.trim_matches(|c: char| {
            matches!(
                c,
                '(' | ')' | '<' | '>' | ',' | ';' | ':' | '"' | '\'' | '`'
            )
        });
        let Some(at_pos) = trimmed.find('@') else {
            continue;
        };
        if at_pos == 0 {
            continue;
        }
        let after = trimmed.get(at_pos.saturating_add(1)..).unwrap_or("");
        if let Some(dot_pos) = after.find('.')
            && dot_pos > 0
            && dot_pos.saturating_add(1) < after.len()
            && !after.contains('/')
        {
            return true;
        }
    }
    false
}

fn has_unsafe_outside_forbid(text: &str) -> bool {
    for line in text.lines() {
        if line.contains("#![forbid(") {
            continue;
        }
        if contains_word_bytes(line.as_bytes(), PAT_UNSAFE_WORD) {
            return true;
        }
    }
    false
}

fn has_new_returning_result(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let Some(tail) = bytes.get(i..) else {
            break;
        };
        if tail.starts_with(PAT_NEW_FN) {
            let sig_end = i.saturating_add(NEW_SIG_SCAN_LEN).min(bytes.len());
            if let Some(sig) = bytes.get(i..sig_end) {
                let stop = sig
                    .iter()
                    .position(|&b| b == b'{' || b == b';')
                    .unwrap_or(sig.len());
                if let Some(header) = sig.get(..stop)
                    && contains_bytes(header, PAT_RESULT_RET)
                {
                    return true;
                }
            }
        }
        i = i.saturating_add(1);
    }
    false
}

fn has_direct_index_or_range_slice(text: &str) -> bool {
    let mut in_attr = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.starts_with("//") {
            continue;
        }
        if line.starts_with("#[") || line.starts_with("#![") {
            in_attr = !line.contains(']');
            continue;
        }
        if in_attr {
            if line.contains(']') {
                in_attr = false;
            }
            continue;
        }
        let bytes = line.as_bytes();
        let mut idx = 0usize;
        while let Some(&b) = bytes.get(idx) {
            if b == b'"' {
                idx = idx.saturating_add(1);
                while let Some(&cb) = bytes.get(idx) {
                    if cb == b'\\' {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if cb == b'"' {
                        break;
                    }
                }
                continue;
            }
            if b == b'\'' {
                let next_is_bs = bytes.get(idx.saturating_add(1)) == Some(&b'\\');
                if next_is_bs && bytes.get(idx.saturating_add(3)) == Some(&b'\'') {
                    idx = idx.saturating_add(4);
                    continue;
                }
                if !next_is_bs && bytes.get(idx.saturating_add(2)) == Some(&b'\'') {
                    idx = idx.saturating_add(3);
                    continue;
                }
            }
            if b == b'[' {
                let prev = if idx == 0 {
                    None
                } else {
                    bytes.get(idx.saturating_sub(1)).copied()
                };
                if let Some(pb) = prev
                    && (is_ident_byte(pb) || pb == b')')
                {
                    return true;
                }
            }
            idx = idx.saturating_add(1);
        }
    }
    false
}

/// リポジトリ全域のソースコード機械品質監査を実行します。
pub fn run_source_quality_audit(repo_root: &PathBuf) -> Result<SourceAuditSummary, String> {
    let entries = Directory::walk_dir_with_options(repo_root, WalkOptions::default())
        .map_err(|e| format!("ソース監査ディレクトリ走査に失敗しました: {e}"))?;
    let current_user = Environment::get_var("USERNAME").unwrap_or_default();
    let user_bytes = current_user.as_bytes();

    let mut violations: Vec<String> = Vec::new();
    let mut rs_files: Vec<(String, usize)> = Vec::new();
    let mut max_rs_path = String::new();
    let mut max_rs_lines = 0usize;
    let mut total_files_checked = 0usize;
    let mut seen_forbid_roots: Vec<String> = Vec::new();

    for entry in entries {
        if entry.entry.is_dir() {
            continue;
        }
        let rel = normalize_rel_path(repo_root.as_path(), entry.entry.path());
        if should_skip_rel(&rel) {
            continue;
        }
        let raw = match File::read_all_bytes(entry.entry.path()) {
            Ok(bytes) => bytes,
            Err(e) => {
                violations.push(format!("{rel}: 読み取り失敗 ({e})"));
                continue;
            }
        };
        total_files_checked = total_files_checked.saturating_add(1);

        if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
            violations.push(format!("{rel}: UTF-8 BOM が検出されました"));
        }
        if raw.contains(&b'\r') {
            violations.push(format!("{rel}: CR/CRLF 改行が検出されました"));
        }
        let Ok(text) = core::str::from_utf8(&raw) else {
            violations.push(format!("{rel}: 不正な UTF-8 バイト列が検出されました"));
            continue;
        };

        if contains_ascii_ci(&raw, BANNED_WORD_ASCII) || contains_bytes(&raw, BANNED_WORD_KATA) {
            violations.push(format!("{rel}: 禁止固有名詞が検出されました"));
        }
        if contains_ascii_ci(&raw, PAT_WIN_USERS)
            || contains_ascii_ci(&raw, PAT_WIN_USERS_SLASH)
            || contains_ascii_ci(&raw, PAT_WSL_USERS)
        {
            violations.push(format!("{rel}: 個人ローカルパスが検出されました"));
        }
        if !is_license_file(&rel) && user_bytes.len() >= 3 && contains_ascii_ci(&raw, user_bytes) {
            violations.push(format!("{rel}: 実行環境ユーザー名文字列が検出されました"));
        }
        if has_email_like_token(text) {
            violations.push(format!("{rel}: メールアドレス形式文字列が検出されました"));
        }

        if rel.ends_with(".rs") {
            audit_rust_file(
                &rel,
                &raw,
                text,
                &mut violations,
                &mut rs_files,
                &mut max_rs_path,
                &mut max_rs_lines,
                &mut seen_forbid_roots,
            );
        }
    }

    for &req in &REQUIRED_FORBID_ROOTS {
        if !seen_forbid_roots.iter().any(|s| s.as_str() == req) {
            violations.push(format!("{req}: 対象ファイルまたは forbid 指定が未検出です"));
        }
    }

    if !violations.is_empty() {
        return Err(format!(
            "ソースコード機械品質監査で {} 件の違反が検出されました:\n  - {}",
            violations.len(),
            violations.join("\n  - ")
        ));
    }

    rs_files.sort_by(|a, b| a.0.cmp(&b.0));
    Console::write_line(&format!(
        "[PASS] ソースコード機械品質監査: 検査 {total_files_checked} ファイル / .rs {} ファイル / 最大 {max_rs_lines} 行 ({max_rs_path})",
        rs_files.len()
    ));

    Ok(SourceAuditSummary {
        rs_files,
        max_rs_path,
        max_rs_lines,
        total_files_checked,
    })
}

#[allow(clippy::too_many_arguments)]
fn audit_rust_file(
    rel: &str,
    raw: &[u8],
    text: &str,
    violations: &mut Vec<String>,
    rs_files: &mut Vec<(String, usize)>,
    max_rs_path: &mut String,
    max_rs_lines: &mut usize,
    seen_forbid_roots: &mut Vec<String>,
) {
    let line_count = count_lines(text);
    if line_count > MAX_RS_LINES {
        violations.push(format!(
            "{rel}: 行数上限超過 ({line_count} 行 > {MAX_RS_LINES} 行)"
        ));
    }
    if line_count > *max_rs_lines {
        *max_rs_lines = line_count;
        *max_rs_path = String::from(rel);
    }
    rs_files.push((String::from(rel), line_count));

    if has_unsafe_outside_forbid(text) {
        violations.push(format!("{rel}: 禁止された低水準キーワードが検出されました"));
    }
    for &(label, pat) in FORBIDDEN_OS_CFG_LIST {
        if contains_bytes(raw, pat) {
            violations.push(format!("{rel}: OS 条件分岐 ({label}) が検出されました"));
        }
    }
    if REQUIRED_FORBID_ROOTS.iter().any(|&p| p == rel) {
        if contains_bytes(raw, PAT_FORBID_UNSAFE) {
            seen_forbid_roots.push(String::from(rel));
        } else {
            violations.push(format!("{rel}: forbid 指定が欠落しています"));
        }
    }
    for &(label, pat) in FORBIDDEN_PANIC_LIST {
        if contains_bytes(raw, pat) {
            violations.push(format!("{rel}: 禁止トークン検出 ({label})"));
        }
    }
    if has_direct_index_or_range_slice(text) {
        violations.push(format!("{rel}: 直接添字または範囲スライスが検出されました"));
    }
    if has_new_returning_result(text) {
        violations.push(format!("{rel}: Result を返す new 命名関数が検出されました"));
    }
}
