use alloc::format;
use alloc::string::String;
use dotrs::System::Diagnostics::{ShutdownSignal, Stopwatch};
use dotrs::System::{Console, KeyCode, KeyEvent, KeyModifiers};

use crate::audio::TetrisAudioEngine;
use crate::domain::{
    AudioConfig, EndReason, FrameInterval, PlayPhase, PlayerCommand, RenderStyle, SessionConfig,
};
use crate::game::GameSession;
use crate::render::render_interactive_frame;

enum InputAction {
    Game(PlayerCommand),
    ToggleMute,
    VolumeDown,
    VolumeUp,
}

struct TerminalSessionGuard;

impl TerminalSessionGuard {
    fn enter(style: RenderStyle) -> Self {
        if matches!(style, RenderStyle::AnsiColor) {
            let _ = Console::enable_virtual_terminal();
        }
        Console::enter_alternate_screen();
        Console::set_cursor_visible(false);
        Console::clear_screen();
        let _ = Console::flush();
        Self
    }
}

impl Drop for TerminalSessionGuard {
    fn drop(&mut self) {
        Console::reset_color();
        Console::set_cursor_visible(true);
        Console::leave_alternate_screen();
        let _ = Console::flush();
    }
}

/// 対話端末でゲームループ（5ms ポーリング＋オーディオ波形補充＋終了ジングル待機）を実行する。
pub fn run_interactive(
    config: SessionConfig,
    audio_cfg: AudioConfig,
    style: RenderStyle,
) -> Result<(), String> {
    if !Console::is_terminal() {
        return Err(String::from(
            "対話端末（TTY）が検出できませんでした。非対話環境では --headless または対話端末で実行してください。",
        ));
    }

    if let Err(err) = ShutdownSignal::install() {
        return Err(format!("終了シグナルハンドラの登録に失敗しました: {err}"));
    }

    let _raw_guard = Console::enable_raw_mode()
        .map_err(|err| format!("Raw モードの有効化に失敗しました: {err}"))?;
    let _screen_guard = TerminalSessionGuard::enter(style);

    let mut session = GameSession::new(config);
    let mut audio = TetrisAudioEngine::create_hardware(audio_cfg, config.start_level())?;
    dispatch_pending_cues(&mut session, &mut audio);
    audio.pump();

    let mut clock = Stopwatch::start_new();
    draw_frame(&session, &audio, style);

    while !ShutdownSignal::is_requested() {
        audio.pump();

        if let Some(ev) = Console::poll_key(FrameInterval::poll_span())
            .map_err(|err| format!("キー入力の待機に失敗しました: {err}"))?
            && let Some(action) = map_key_event(ev)
        {
            match action {
                InputAction::ToggleMute => {
                    audio.toggle_mute();
                    draw_frame(&session, &audio, style);
                }
                InputAction::VolumeDown => {
                    audio.volume_down();
                    draw_frame(&session, &audio, style);
                }
                InputAction::VolumeUp => {
                    audio.volume_up();
                    draw_frame(&session, &audio, style);
                }
                InputAction::Game(cmd) => {
                    if handle_game_command(&mut session, &mut audio, &mut clock, cmd) {
                        break;
                    }
                    dispatch_pending_cues(&mut session, &mut audio);
                    draw_frame(&session, &audio, style);
                }
            }
            audio.pump();
        }

        if session.phase() == PlayPhase::Running && clock.elapsed_millis() >= FrameInterval::BASE_MS
        {
            clock.restart();
            session.advance_tick();
            dispatch_pending_cues(&mut session, &mut audio);
            audio.pump();
            draw_frame(&session, &audio, style);
        }
    }

    Ok(())
}

fn handle_game_command(
    session: &mut GameSession,
    _audio: &mut TetrisAudioEngine,
    clock: &mut Stopwatch,
    cmd: PlayerCommand,
) -> bool {
    if cmd == PlayerCommand::Quit {
        session.apply_command(PlayerCommand::Quit);
        return true;
    }
    if matches!(session.phase(), PlayPhase::Ended(_)) && cmd != PlayerCommand::Restart {
        return false;
    }
    let was_restart = cmd == PlayerCommand::Restart;
    session.apply_command(cmd);
    if was_restart {
        clock.restart();
    }
    session.phase() == PlayPhase::Ended(EndReason::UserQuit)
}

fn dispatch_pending_cues(session: &mut GameSession, audio: &mut TetrisAudioEngine) {
    for cue in session.drain_sound_cues() {
        audio.dispatch_cue(cue);
    }
}

fn draw_frame(session: &GameSession, audio: &TetrisAudioEngine, style: RenderStyle) {
    let snapshot = session.snapshot();
    let audio_hud = audio.status_hud(snapshot.danger());
    let frame = render_interactive_frame(snapshot, audio_hud, style);
    Console::write(&frame);
    let _ = Console::flush();
}

fn map_key_event(ev: KeyEvent) -> Option<InputAction> {
    if ev.modifiers.contains(KeyModifiers::CONTROL) && matches!(ev.code, KeyCode::Char('c' | 'C')) {
        return Some(InputAction::Game(PlayerCommand::Quit));
    }
    match ev.code {
        KeyCode::Left | KeyCode::Char('a' | 'A') => {
            Some(InputAction::Game(PlayerCommand::MoveLeft))
        }
        KeyCode::Right | KeyCode::Char('d' | 'D') => {
            Some(InputAction::Game(PlayerCommand::MoveRight))
        }
        KeyCode::Down | KeyCode::Char('s' | 'S') => {
            Some(InputAction::Game(PlayerCommand::SoftDrop))
        }
        KeyCode::Char(' ') => Some(InputAction::Game(PlayerCommand::HardDrop)),
        KeyCode::Up | KeyCode::Char('x' | 'X' | 'w' | 'W') => {
            Some(InputAction::Game(PlayerCommand::RotateCw))
        }
        KeyCode::Char('z' | 'Z') => Some(InputAction::Game(PlayerCommand::RotateCcw)),
        KeyCode::Char('c' | 'C') => Some(InputAction::Game(PlayerCommand::Hold)),
        KeyCode::Char('p' | 'P') => Some(InputAction::Game(PlayerCommand::TogglePause)),
        KeyCode::Char('r' | 'R') => Some(InputAction::Game(PlayerCommand::Restart)),
        KeyCode::Char('m' | 'M') => Some(InputAction::ToggleMute),
        KeyCode::Char('-' | '_' | '[') => Some(InputAction::VolumeDown),
        KeyCode::Char('+' | '=' | ']') => Some(InputAction::VolumeUp),
        KeyCode::Char('q' | 'Q') | KeyCode::Escape => Some(InputAction::Game(PlayerCommand::Quit)),
        _ => None,
    }
}
