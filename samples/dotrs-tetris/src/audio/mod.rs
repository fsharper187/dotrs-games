pub mod score;
pub mod sfx;

use alloc::format;
use alloc::string::String;
use dotrs_audio::{
    ActiveBackend, AudioMixer, AudioMixerOptions, AudioOutputOptions, AudioOutputStream,
    AudioQuota, DeviceFallbackPolicy, DriveMode, LinuxBackendPolicy, LinuxOutputOptions,
    MasterLimiterConfig, MixerBus, OutputTarget, PanLaw, SequencerLoopMode, ShareMode,
    SoftClipMode, SongScore, VoiceStealPolicy, WindowsBackend, WindowsOutputOptions,
    parse_mml_song_with_quota,
};

use self::score::{MAIN_BGM_MML, TOPOUT_JINGLE_MML, VICTORY_JINGLE_MML};
use self::sfx::SfxBank;
use crate::domain::{
    AudioBackendLabel, AudioConfig, AudioStatusHud, AudioVerifySummary, DangerState, EndReason,
    InputScript, MasterVolume, MuteState, PlayPhase, SoundCue, SpeedLevel, TickLimit,
};
use crate::game::GameSession;

const SAMPLE_RATE_HZ: u32 = 48_000;
const CHANNELS: u16 = 2;
const STREAM_BUFFER_FRAMES: usize = 4_096;
const TARGET_BUFFERED_FRAMES: usize = 2_048;
const DECLICK_DECAY_FRAMES: usize = 64;

const MAX_SYNTH_VOICES: usize = 16;
const MAX_CLIP_VOICES: usize = 4;
const PARAMETER_SMOOTHING_FRAMES: u32 = 32;
const INITIAL_SETTLE_SAMPLES: usize = (PARAMETER_SMOOTHING_FRAMES as usize) * (CHANNELS as usize);
const LIMITER_THRESHOLD: f32 = 0.85f32;
const LIMITER_CEILING: f32 = 0.98f32;

const BUS_GAIN_BGM: f32 = 0.72f32;
const BUS_GAIN_SFX: f32 = 0.92f32;
const BUS_GAIN_UI: f32 = 0.85f32;
const VOLUME_PERCENT_SCALE: f32 = 0.01f32;

const TEMPO_BASE: f32 = 1.00f32;
const TEMPO_LEVEL_STEP: f32 = 0.02f32;
const TEMPO_CRITICAL_MULT: f32 = 1.18f32;
const TEMPO_MAX_SCALE: f32 = 1.50f32;

const VERIFY_STEP_FRAMES: usize = 480;
const VERIFY_END_JINGLE_FRAMES: usize = 2_400;
const MAX_VERIFY_RENDER_FRAMES: usize = 96_000;
const VERIFY_PEAK_THRESHOLD: f32 = 0.001f32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BgmTrackKind {
    MainLoop,
    Jingle,
}

/// 5ms メインループ周期補充方式で駆動する `dotrs-audio` 統合エンジン。
pub struct TetrisAudioEngine {
    stream: AudioOutputStream,
    mixer: AudioMixer,
    sfx: SfxBank,
    main_bgm: SongScore,
    victory_jingle: SongScore,
    topout_jingle: SongScore,
    volume: MasterVolume,
    mute: MuteState,
    current_level: SpeedLevel,
    current_danger: DangerState,
    track_kind: BgmTrackKind,
}

impl TetrisAudioEngine {
    /// 対話モード向けにハードウェア出力（デバイス不在時は Null 自動退避）で初期化する。
    pub fn create_hardware(
        audio_cfg: AudioConfig,
        start_level: SpeedLevel,
    ) -> Result<Self, String> {
        let stream_opts = AudioOutputOptions::new()
            .with_sample_rate(SAMPLE_RATE_HZ)
            .with_channels(CHANNELS)
            .with_buffer_frames(STREAM_BUFFER_FRAMES)
            .with_declick_decay_frames(DECLICK_DECAY_FRAMES)
            .with_target(OutputTarget::Hardware)
            .with_drive_mode(DriveMode::EventAsync)
            .with_fallback_policy(DeviceFallbackPolicy::FallbackToNull)
            .with_windows(
                WindowsOutputOptions::new()
                    .with_backend(WindowsBackend::Wasapi)
                    .with_share_mode(ShareMode::Shared),
            )
            .with_linux(LinuxOutputOptions::new().with_backend(LinuxBackendPolicy::PulseThenAlsa));
        Self::create_with_options(stream_opts, audio_cfg, start_level)
    }

    /// `--headless --audio-verify` 向けに Memory ターゲットで初期化する。
    pub fn create_memory_verify(
        audio_cfg: AudioConfig,
        start_level: SpeedLevel,
    ) -> Result<Self, String> {
        let stream_opts = AudioOutputOptions::new()
            .with_sample_rate(SAMPLE_RATE_HZ)
            .with_channels(CHANNELS)
            .with_buffer_frames(STREAM_BUFFER_FRAMES)
            .with_declick_decay_frames(DECLICK_DECAY_FRAMES)
            .with_target(OutputTarget::Memory);
        Self::create_with_options(stream_opts, audio_cfg, start_level)
    }

    fn create_with_options(
        stream_opts: AudioOutputOptions,
        audio_cfg: AudioConfig,
        start_level: SpeedLevel,
    ) -> Result<Self, String> {
        let stream = AudioOutputStream::create(&stream_opts)
            .map_err(|err| format!("オーディオ出力ストリームの初期化に失敗しました: {err}"))?;

        let limiter = MasterLimiterConfig::new()
            .with_enabled(true)
            .with_threshold(LIMITER_THRESHOLD)
            .with_ceiling(LIMITER_CEILING);
        let mixer_opts = AudioMixerOptions::new()
            .with_sample_rate(SAMPLE_RATE_HZ)
            .with_channels(CHANNELS)
            .with_max_synth_voices(MAX_SYNTH_VOICES)
            .with_max_clip_voices(MAX_CLIP_VOICES)
            .with_steal_policy(VoiceStealPolicy::StealOldest)
            .with_pan_law(PanLaw::ConstantPower)
            .with_parameter_smoothing_frames(PARAMETER_SMOOTHING_FRAMES)
            .with_chiptune_enabled(false)
            .with_general_synth_enabled(false)
            .with_limiter(limiter)
            .with_soft_clip_mode(SoftClipMode::PolynomialCubic);
        let mut mixer = AudioMixer::create(&mixer_opts)
            .map_err(|err| format!("オーディオミキサの初期化に失敗しました: {err}"))?;

        mixer.set_bus_gain(MixerBus::Bgm, BUS_GAIN_BGM);
        mixer.set_bus_gain(MixerBus::Sfx, BUS_GAIN_SFX);
        mixer.set_bus_gain(MixerBus::Ui, BUS_GAIN_UI);

        let volume = audio_cfg.volume();
        let mute = audio_cfg.initial_mute();
        mixer.set_bus_gain(
            MixerBus::Master,
            (volume.as_percent() as f32) * VOLUME_PERCENT_SCALE,
        );
        mixer.set_bus_mute(MixerBus::Master, mute.is_muted());

        // 初期バスゲイン・ミュートのスムーザーを無音状態で目標値へ収束させ、冒頭クリック漏れを防ぐ。
        let mut settle_buf = [0.0f32; INITIAL_SETTLE_SAMPLES];
        let _ = mixer.render_interleaved(&mut settle_buf);

        let sfx = SfxBank::register_all(&mut mixer)
            .map_err(|err| format!("効果音パッチの登録に失敗しました: {err}"))?;

        let quota = AudioQuota::new();
        let main_bgm = parse_mml_song_with_quota(MAIN_BGM_MML, &quota)
            .map_err(|err| format!("メイン BGM の MML 解析に失敗しました: {err}"))?;
        let victory_jingle = parse_mml_song_with_quota(VICTORY_JINGLE_MML, &quota)
            .map_err(|err| format!("勝利ジングルの MML 解析に失敗しました: {err}"))?;
        let topout_jingle = parse_mml_song_with_quota(TOPOUT_JINGLE_MML, &quota)
            .map_err(|err| format!("ゲームオーバージングルの MML 解析に失敗しました: {err}"))?;

        let mut engine = Self {
            stream,
            mixer,
            sfx,
            main_bgm,
            victory_jingle,
            topout_jingle,
            volume,
            mute,
            current_level: start_level,
            current_danger: DangerState::Normal,
            track_kind: BgmTrackKind::MainLoop,
        };
        engine.start_main_bgm(start_level);
        Ok(engine)
    }

    fn start_main_bgm(&mut self, level: SpeedLevel) {
        self.current_level = level;
        self.current_danger = DangerState::Normal;
        self.track_kind = BgmTrackKind::MainLoop;
        let _ = self
            .mixer
            .play_bgm_score(self.main_bgm.clone(), SequencerLoopMode::Infinite);
        self.apply_bgm_tempo();
    }

    fn start_jingle(&mut self, score: SongScore) {
        self.track_kind = BgmTrackKind::Jingle;
        self.mixer.set_bgm_tempo_scale(TEMPO_BASE);
        let _ = self.mixer.play_bgm_score(score, SequencerLoopMode::OneShot);
    }

    fn apply_bgm_tempo(&mut self) {
        if self.track_kind != BgmTrackKind::MainLoop {
            self.mixer.set_bgm_tempo_scale(TEMPO_BASE);
            return;
        }
        let level_steps = self.current_level.get().saturating_sub(1) as f32;
        let base = TEMPO_BASE + level_steps * TEMPO_LEVEL_STEP;
        let scaled = if self.current_danger.is_critical() {
            let boosted = base * TEMPO_CRITICAL_MULT;
            if boosted > TEMPO_MAX_SCALE {
                TEMPO_MAX_SCALE
            } else {
                boosted
            }
        } else {
            base
        };
        self.mixer.set_bgm_tempo_scale(scaled);
    }

    /// 純粋状態機械から発生した音声イベントをディスパッチする。
    pub fn dispatch_cue(&mut self, cue: SoundCue) {
        match cue {
            SoundCue::SessionStarted { level } => {
                self.start_main_bgm(level);
            }
            SoundCue::MoveHorizontal { col, width } => {
                self.sfx.play_move(&mut self.mixer, col, width);
            }
            SoundCue::Rotate {
                wall_kick,
                t_spin_ready,
            } => {
                self.sfx
                    .play_rotate(&mut self.mixer, wall_kick, t_spin_ready);
            }
            SoundCue::SoftDropStep => {
                self.sfx.play_soft_drop(&mut self.mixer);
            }
            SoundCue::HardDrop { distance } => {
                self.sfx.play_hard_drop(&mut self.mixer, distance);
            }
            SoundCue::PieceLanded => {
                self.sfx.play_landed(&mut self.mixer);
            }
            SoundCue::PieceLocked => {
                self.sfx.play_locked(&mut self.mixer);
            }
            SoundCue::HoldSwap => {
                self.sfx.play_hold_swap(&mut self.mixer);
            }
            SoundCue::HoldRejected => {
                self.sfx.play_hold_rejected(&mut self.mixer);
            }
            SoundCue::LineClear {
                kind,
                b2b,
                combo,
                perfect_clear,
            } => {
                self.sfx
                    .play_line_clear(&mut self.mixer, kind, b2b, combo, perfect_clear);
            }
            SoundCue::LevelUp { new_level } => {
                self.current_level = new_level;
                self.apply_bgm_tempo();
                self.sfx.play_level_up(&mut self.mixer);
            }
            SoundCue::DangerChanged { state } => {
                self.current_danger = state;
                self.apply_bgm_tempo();
                if state.is_critical() {
                    self.sfx.play_danger_alert(&mut self.mixer);
                }
            }
            SoundCue::PauseToggled { paused } => {
                self.sfx.play_pause_toggle(&mut self.mixer, paused);
                if paused {
                    self.mixer.pause_bgm_sequencer();
                } else {
                    self.mixer.resume_bgm_sequencer();
                }
            }
            SoundCue::GameEnded { reason } => match reason {
                EndReason::Victory => {
                    let score = self.victory_jingle.clone();
                    self.start_jingle(score);
                }
                EndReason::TopOut => {
                    let score = self.topout_jingle.clone();
                    self.start_jingle(score);
                    self.sfx.play_topout_crash(&mut self.mixer);
                }
                EndReason::UserQuit | EndReason::TickLimitReached | EndReason::ScriptCompleted => {}
            },
        }
    }

    /// 5ms 周期ループで呼び出し、先読み水位まで出力ストリームへ波形を補充する。
    pub fn pump(&mut self) {
        let _ = self
            .mixer
            .fill_stream_up_to(&mut self.stream, TARGET_BUFFERED_FRAMES);
    }

    /// マスターミュート状態を反転し、解除時は UI 確認音を鳴らす。
    pub fn toggle_mute(&mut self) {
        self.mute = self.mute.toggle();
        self.mixer
            .set_bus_mute(MixerBus::Master, self.mute.is_muted());
        if !self.mute.is_muted() {
            self.sfx.play_unmute_blip(&mut self.mixer);
        }
    }

    /// マスター音量を 1 ステップ下げる。
    pub fn volume_down(&mut self) {
        self.volume = self.volume.step_down();
        self.mixer.set_bus_gain(
            MixerBus::Master,
            (self.volume.as_percent() as f32) * VOLUME_PERCENT_SCALE,
        );
    }

    /// マスター音量を 1 ステップ上げる。
    pub fn volume_up(&mut self) {
        self.volume = self.volume.step_up();
        self.mixer.set_bus_gain(
            MixerBus::Master,
            (self.volume.as_percent() as f32) * VOLUME_PERCENT_SCALE,
        );
    }

    /// HUD 表示用の純粋音声ステータス値を返す。
    pub fn status_hud(&self, danger: DangerState) -> AudioStatusHud {
        let backend = self.backend_label();
        AudioStatusHud::new(backend, self.mute, self.volume, danger)
    }

    fn backend_label(&self) -> AudioBackendLabel {
        if self.stream.is_fallback_active() {
            return AudioBackendLabel::NoDevice;
        }
        match self.stream.active_backend() {
            ActiveBackend::Wasapi => AudioBackendLabel::Wasapi,
            ActiveBackend::PulseSocket => AudioBackendLabel::Pulse,
            ActiveBackend::AlsaLib | ActiveBackend::AlsaIoctl => AudioBackendLabel::Alsa,
            ActiveBackend::Memory => AudioBackendLabel::Memory,
            ActiveBackend::Null => AudioBackendLabel::NoDevice,
        }
    }

    fn render_verify_chunk(&mut self, frames: usize, rendered_total: &mut usize) {
        let remaining = MAX_VERIFY_RENDER_FRAMES.saturating_sub(*rendered_total);
        let step = frames.min(remaining);
        if step == 0 {
            return;
        }
        if let Ok(written) = self.mixer.render_frames_to_stream(&mut self.stream, step) {
            let _ = self.stream.pump_device_frames(written);
            *rendered_total = rendered_total.saturating_add(written);
        }
    }
}

/// `--headless --audio-verify` 用に Memory バックエンドで実エンジンを駆動し波形を検証する。
pub fn run_headless_audio_verify(
    session: &mut GameSession,
    script: Option<&InputScript>,
    tick_limit: TickLimit,
    audio_cfg: AudioConfig,
) -> Result<AudioVerifySummary, String> {
    let start_level = session.snapshot().level();
    let mut engine = TetrisAudioEngine::create_memory_verify(audio_cfg, start_level)?;
    let mut total_cues = 0u64;
    let mut total_frames = 0usize;

    session.run_headless_with_observer(script, tick_limit, |sess| {
        let mut saw_cue = false;
        for cue in sess.drain_sound_cues() {
            engine.dispatch_cue(cue);
            total_cues = total_cues.saturating_add(1);
            saw_cue = true;
        }
        if saw_cue {
            engine.render_verify_chunk(VERIFY_STEP_FRAMES, &mut total_frames);
        }
    });

    if matches!(
        session.phase(),
        PlayPhase::Ended(EndReason::Victory) | PlayPhase::Ended(EndReason::TopOut)
    ) {
        engine.render_verify_chunk(VERIFY_END_JINGLE_FRAMES, &mut total_frames);
    } else if total_frames == 0 {
        engine.render_verify_chunk(VERIFY_STEP_FRAMES, &mut total_frames);
    }

    let samples = engine.stream.captured_device_samples();
    let mut peak = 0.0f32;
    let mut all_valid = !samples.is_empty();
    for &sample in samples {
        if !sample.is_finite() || !(-1.0f32..=1.0f32).contains(&sample) {
            all_valid = false;
            break;
        }
        let abs = if sample < 0.0f32 { -sample } else { sample };
        if abs > peak {
            peak = abs;
        }
    }
    let waveform_ok = all_valid && peak > VERIFY_PEAK_THRESHOLD;

    Ok(AudioVerifySummary::new(
        engine.backend_label(),
        total_cues,
        total_frames as u64,
        waveform_ok,
    ))
}
