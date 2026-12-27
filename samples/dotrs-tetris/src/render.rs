use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use crate::domain::{
    ActionNotice, AudioBackendLabel, AudioStatusHud, AudioVerifySummary, BackToBackState,
    BoardOccupancy, CellPos, EndReason, GameMode, GlyphPalette, HoldSlot, PlayPhase, RenderStyle,
};
use crate::game::{GameSnapshot, RenderCell};
use crate::piece::TetrominoKind;

/// ヘッドレス出力（固定キー順サマリ＋可視領域 ASCII 盤面）を生成する。
pub fn render_headless_report(snapshot: GameSnapshot<'_>) -> String {
    render_headless_report_with_audio(snapshot, None)
}

/// 音声検証サマリ付きヘッドレス出力を生成する（`None` 時は既存出力と完全一致）。
pub fn render_headless_report_with_audio(
    snapshot: GameSnapshot<'_>,
    audio_summary: Option<AudioVerifySummary>,
) -> String {
    let mut out = String::new();
    let size = snapshot.board_size();
    let phase = snapshot.phase();

    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_PHASE,
        GlyphPalette::KV_SEP,
        phase.as_tag()
    );
    if let PlayPhase::Ended(reason) = phase {
        let _ = writeln!(
            out,
            "{}{}{}",
            GlyphPalette::KEY_REASON,
            GlyphPalette::KV_SEP,
            reason.as_tag()
        );
    }
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_MODE,
        GlyphPalette::KV_SEP,
        snapshot.mode().as_tag()
    );
    let _ = writeln!(
        out,
        "{}{}{}{}{}",
        GlyphPalette::KEY_SIZE,
        GlyphPalette::KV_SEP,
        size.width(),
        GlyphPalette::BOARD_DIM_SEP,
        size.height()
    );
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_SCORE,
        GlyphPalette::KV_SEP,
        snapshot.score()
    );
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_LINES,
        GlyphPalette::KV_SEP,
        snapshot.lines()
    );
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_LEVEL,
        GlyphPalette::KV_SEP,
        snapshot.level()
    );
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_TICKS,
        GlyphPalette::KV_SEP,
        snapshot.ticks()
    );
    let hold_tag = match snapshot.hold() {
        HoldSlot::Empty => GlyphPalette::NONE_TAG,
        HoldSlot::Occupied(kind) => kind.as_tag(),
    };
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_HOLD,
        GlyphPalette::KV_SEP,
        hold_tag
    );
    let [n1, n2, n3] = snapshot.next().preview();
    let _ = writeln!(
        out,
        "{}{}{}{}{}{}{}",
        GlyphPalette::KEY_NEXT,
        GlyphPalette::KV_SEP,
        n1.as_tag(),
        GlyphPalette::LIST_SEP,
        n2.as_tag(),
        GlyphPalette::LIST_SEP,
        n3.as_tag()
    );
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_B2B,
        GlyphPalette::KV_SEP,
        snapshot.b2b().as_tag()
    );
    let _ = writeln!(
        out,
        "{}{}{}",
        GlyphPalette::KEY_COMBO,
        GlyphPalette::KV_SEP,
        snapshot.combo()
    );
    if let Some(audio) = audio_summary {
        let _ = writeln!(
            out,
            "{}{}{}",
            GlyphPalette::KEY_AUDIO_BACKEND,
            GlyphPalette::KV_SEP,
            audio.backend().verify_tag()
        );
        let _ = writeln!(
            out,
            "{}{}{}",
            GlyphPalette::KEY_AUDIO_CUES,
            GlyphPalette::KV_SEP,
            audio.cues()
        );
        let _ = writeln!(
            out,
            "{}{}{}",
            GlyphPalette::KEY_AUDIO_FRAMES,
            GlyphPalette::KV_SEP,
            audio.frames()
        );
        let _ = writeln!(
            out,
            "{}{}{}",
            GlyphPalette::KEY_AUDIO_WAVEFORM_OK,
            GlyphPalette::KV_SEP,
            audio.waveform_ok()
        );
    }
    out.push_str(GlyphPalette::KEY_BOARD_HEADER);
    out.push(GlyphPalette::NEWLINE);

    for row in size.visible_rows_top_down() {
        out.push_str(GlyphPalette::WALL_LEFT);
        for col in size.cols() {
            let cell = snapshot.cell_view_at(CellPos::new(col, row));
            write_cell(&mut out, cell, RenderStyle::PlainAscii);
        }
        out.push_str(GlyphPalette::WALL_RIGHT);
        out.push(GlyphPalette::NEWLINE);
    }

    out.push_str(GlyphPalette::WALL_LEFT);
    for _ in size.cols() {
        out.push_str(GlyphPalette::FLOOR_CELL);
    }
    out.push_str(GlyphPalette::WALL_RIGHT);
    out.push(GlyphPalette::NEWLINE);
    out
}

/// 対話モード向けの 1 フレーム文字列（盤面＋右横 HUD）を生成する。
pub fn render_interactive_frame(
    snapshot: GameSnapshot<'_>,
    audio_hud: AudioStatusHud,
    style: RenderStyle,
) -> String {
    let mut out = String::new();
    let use_ansi = matches!(style, RenderStyle::AnsiColor);
    let size = snapshot.board_size();
    let hud_lines = build_hud_lines(snapshot, audio_hud, use_ansi);
    let mut hud_iter = hud_lines.iter();

    if use_ansi {
        out.push_str(GlyphPalette::ANSI_HOME);
        out.push_str(GlyphPalette::ANSI_HUD);
    }
    let _ = write!(
        out,
        "dotrs-tetris [{}] ({}x{})",
        snapshot.phase().as_tag(),
        size.width(),
        size.height()
    );
    match snapshot.phase() {
        PlayPhase::Ended(EndReason::Victory) => {
            let _ = write!(out, " - {}", GlyphPalette::VICTORY_BANNER);
        }
        PlayPhase::Ended(EndReason::TopOut) => {
            let _ = write!(out, " - {}", GlyphPalette::GAME_OVER_BANNER);
        }
        PlayPhase::Ended(reason) => {
            let _ = write!(out, " - {}", reason.as_tag());
        }
        PlayPhase::Running | PlayPhase::Paused => {}
    }
    if use_ansi {
        out.push_str(GlyphPalette::ANSI_RESET);
        out.push_str(GlyphPalette::ANSI_CLEAR_EOL);
    }
    out.push(GlyphPalette::NEWLINE);

    for row in size.visible_rows_top_down() {
        write_wall(&mut out, GlyphPalette::WALL_LEFT, use_ansi);
        for col in size.cols() {
            let cell = snapshot.cell_view_at(CellPos::new(col, row));
            write_cell(&mut out, cell, style);
        }
        write_wall(&mut out, GlyphPalette::WALL_RIGHT, use_ansi);
        if let Some(hud) = hud_iter.next() {
            out.push_str("  ");
            out.push_str(hud);
        }
        if use_ansi {
            out.push_str(GlyphPalette::ANSI_CLEAR_EOL);
        }
        out.push(GlyphPalette::NEWLINE);
    }

    write_wall(&mut out, GlyphPalette::WALL_LEFT, use_ansi);
    for _ in size.cols() {
        write_wall(&mut out, GlyphPalette::FLOOR_CELL, use_ansi);
    }
    write_wall(&mut out, GlyphPalette::WALL_RIGHT, use_ansi);
    if let Some(hud) = hud_iter.next() {
        out.push_str("  ");
        out.push_str(hud);
    }
    if use_ansi {
        out.push_str(GlyphPalette::ANSI_CLEAR_EOL);
    }
    out.push(GlyphPalette::NEWLINE);

    for remaining in hud_iter {
        out.push_str(remaining);
        if use_ansi {
            out.push_str(GlyphPalette::ANSI_CLEAR_EOL);
        }
        out.push(GlyphPalette::NEWLINE);
    }

    out.push_str(GlyphPalette::GUIDE_LINE_1);
    finish_line(&mut out, use_ansi);
    out.push_str(GlyphPalette::GUIDE_LINE_2);
    finish_line(&mut out, use_ansi);
    out.push_str(GlyphPalette::GUIDE_LINE_3);
    finish_line(&mut out, use_ansi);
    out
}

fn finish_line(out: &mut String, use_ansi: bool) {
    if use_ansi {
        out.push_str(GlyphPalette::ANSI_CLEAR_EOL);
    }
    out.push(GlyphPalette::NEWLINE);
}

fn write_wall(out: &mut String, text: &str, use_ansi: bool) {
    if use_ansi {
        out.push_str(GlyphPalette::ANSI_WALL);
        out.push_str(text);
        out.push_str(GlyphPalette::ANSI_RESET);
    } else {
        out.push_str(text);
    }
}

fn write_cell(out: &mut String, cell: RenderCell, style: RenderStyle) {
    let use_ansi = matches!(style, RenderStyle::AnsiColor);
    match cell {
        RenderCell::Empty => {
            if use_ansi {
                out.push_str(GlyphPalette::ANSI_WALL);
                out.push_str(GlyphPalette::EMPTY_COLOR);
                out.push_str(GlyphPalette::ANSI_RESET);
            } else {
                out.push_str(GlyphPalette::EMPTY_ASCII);
            }
        }
        RenderCell::Ghost => {
            if use_ansi {
                out.push_str(GlyphPalette::ANSI_GHOST);
                out.push_str(GlyphPalette::GHOST_CELL);
                out.push_str(GlyphPalette::ANSI_RESET);
            } else {
                out.push_str(GlyphPalette::GHOST_CELL);
            }
        }
        RenderCell::Mino(kind) => write_mino(out, kind, use_ansi),
    }
}

fn write_mino(out: &mut String, kind: TetrominoKind, use_ansi: bool) {
    if use_ansi {
        out.push_str(kind.ansi_color());
        out.push_str(GlyphPalette::COLOR_CELL);
        out.push_str(GlyphPalette::ANSI_RESET);
    } else {
        out.push_str(kind.ascii_cell());
    }
}

fn format_sound_line(audio_hud: AudioStatusHud) -> String {
    if matches!(
        audio_hud.backend(),
        AudioBackendLabel::NoDevice | AudioBackendLabel::Disabled
    ) {
        return format!("SOUND: OFF [{}]", AudioBackendLabel::TAG_NO_DEVICE);
    }
    if audio_hud.mute().is_muted() {
        return format!("SOUND: MUTED ({}%)", audio_hud.volume());
    }
    format!(
        "SOUND: ON {}% [{}]",
        audio_hud.volume(),
        audio_hud.backend().hud_tag()
    )
}

fn build_hud_lines(
    snapshot: GameSnapshot<'_>,
    audio_hud: AudioStatusHud,
    use_ansi: bool,
) -> Vec<String> {
    let mut lines = Vec::new();
    let hold_str = match snapshot.hold() {
        HoldSlot::Empty => GlyphPalette::NONE_TAG,
        HoldSlot::Occupied(kind) => kind.as_tag(),
    };
    let [n1, n2, n3] = snapshot.next().preview();
    let mode_str = match snapshot.mode() {
        GameMode::Marathon => String::from(GameMode::MARATHON_TAG),
        GameMode::Sprint(target) => format!("{} ({})", GameMode::SPRINT_TAG, target),
    };

    let level_line = if audio_hud.danger().is_critical() {
        if use_ansi {
            format!(
                "LEVEL : {} {}{}{}",
                snapshot.level(),
                GlyphPalette::ANSI_DANGER,
                GlyphPalette::HURRY_TAG,
                GlyphPalette::ANSI_RESET
            )
        } else {
            format!("LEVEL : {} {}", snapshot.level(), GlyphPalette::HURRY_TAG)
        }
    } else {
        format!("LEVEL : {}", snapshot.level())
    };

    lines.push(format!("HOLD  : {hold_str}"));
    lines.push(format!(
        "NEXT  : {} {} {}",
        n1.as_tag(),
        n2.as_tag(),
        n3.as_tag()
    ));
    lines.push(String::new());
    lines.push(format!("MODE  : {mode_str}"));
    lines.push(format!("SCORE : {}", snapshot.score()));
    lines.push(format!("LINES : {}", snapshot.lines()));
    lines.push(level_line);
    lines.push(format!("B2B   : {}", snapshot.b2b().as_tag()));
    lines.push(format!("COMBO : {}", snapshot.combo()));
    lines.push(format_sound_line(audio_hud));

    match snapshot.phase() {
        PlayPhase::Ended(EndReason::Victory) => {
            lines.push(String::new());
            lines.push(String::from(GlyphPalette::VICTORY_BANNER));
        }
        PlayPhase::Ended(EndReason::TopOut) => {
            lines.push(String::new());
            lines.push(String::from(GlyphPalette::GAME_OVER_BANNER));
        }
        _ => {}
    }

    if let ActionNotice::Clear {
        kind,
        b2b_applied,
        perfect_clear,
    } = snapshot.notice()
    {
        lines.push(String::new());
        lines.push(format!("EVENT : {}", kind.label()));
        if b2b_applied == BackToBackState::Active {
            lines.push(String::from("BONUS : BACK-TO-BACK x1.5"));
        }
        if perfect_clear == BoardOccupancy::Empty {
            lines.push(String::from("BONUS : PERFECT CLEAR"));
        }
    }

    lines
}
