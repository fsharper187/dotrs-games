pub mod patches;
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

use self::score::{GAME_OVER_JINGLE_MML, MAIN_BGM_MML, VICTORY_JINGLE_MML};
use self::sfx::SfxBank;
use crate::domain::{
    AudioBackendLabel, AudioConfig, AudioStatusHud, AudioVerifySummary, BgmTempoScale, EndReason,
    InputScript, MasterVolume, MuteState, PauseState, PlayPhase, SessionStartKind, SoundCue,
    SpeedLevel, TickLimit, VolumeStepOutcome,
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
const RESTART_SFX_FADE_FRAMES: u32 = 16;

const VERIFY_CUE_FRAMES: usize = 160;
const VERIFY_IDLE_FRAMES: usize = 96;
const VERIFY_WARM_WINDOW_FRAMES: usize = 9_600;
const VERIFY_END_JINGLE_FRAMES: usize = 3_600;
const MAX_VERIFY_LOOP_FRAMES: usize = 144_000;
const MAX_VERIFY_TOTAL_FRAMES: usize = MAX_VERIFY_LOOP_FRAMES + VERIFY_END_JINGLE_FRAMES;
const VERIFY_PEAK_THRESHOLD: f32 = 0.001f32;
const PEAK_MICRO_SCALE: f32 = 1_000_000.0f32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BgmTrackKind {
    MainLoop,
    Jingle,
}

/// 5ms メインループ周期補充方式で駆動する `dotrs-audio` 統合エンジン。
pub struct GameAudioEngine {
    stream: AudioOutputStream,
    mixer: AudioMixer,
    sfx: SfxBank,
    main_bgm: SongScore,
    victory_jingle: SongScore,
    game_over_jingle: SongScore,
    volume: MasterVolume,
    mute: MuteState,
    current_speed: SpeedLevel,
    track_kind: BgmTrackKind,
}

impl GameAudioEngine {
    /// 対話モード向けにハードウェア出力（デバイス不在時は Null 自動退避）で初期化する。
    pub fn create_hardware(audio_cfg: AudioConfig) -> Result<Self, String> {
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
        Self::create_with_options(stream_opts, audio_cfg)
    }

    /// `--headless --audio-verify` 向けに Memory ターゲットで初期化する。
    pub fn create_memory_verify(audio_cfg: AudioConfig) -> Result<Self, String> {
        let stream_opts = AudioOutputOptions::new()
            .with_sample_rate(SAMPLE_RATE_HZ)
            .with_channels(CHANNELS)
            .with_buffer_frames(STREAM_BUFFER_FRAMES)
            .with_declick_decay_frames(DECLICK_DECAY_FRAMES)
            .with_target(OutputTarget::Memory);
        Self::create_with_options(stream_opts, audio_cfg)
    }

    fn create_with_options(
        stream_opts: AudioOutputOptions,
        audio_cfg: AudioConfig,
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

        // BGM 開始前の無音状態で初期バススムーザー（32 フレーム）を収束させ、冒頭の音漏れをゼロにする。
        let mut settle_buf = [0.0f32; INITIAL_SETTLE_SAMPLES];
        let _ = mixer.render_interleaved(&mut settle_buf);

        let sfx = SfxBank::register_all(&mut mixer)
            .map_err(|err| format!("効果音パッチの登録に失敗しました: {err}"))?;

        let quota = AudioQuota::new();
        let main_bgm = parse_mml_song_with_quota(MAIN_BGM_MML, &quota)
            .map_err(|err| format!("メイン BGM の MML 解析に失敗しました: {err}"))?;
        let victory_jingle = parse_mml_song_with_quota(VICTORY_JINGLE_MML, &quota)
            .map_err(|err| format!("勝利ジングルの MML 解析に失敗しました: {err}"))?;
        let game_over_jingle = parse_mml_song_with_quota(GAME_OVER_JINGLE_MML, &quota)
            .map_err(|err| format!("ゲームオーバージングルの MML 解析に失敗しました: {err}"))?;

        let mut engine = Self {
            stream,
            mixer,
            sfx,
            main_bgm,
            victory_jingle,
            game_over_jingle,
            volume,
            mute,
            current_speed: SpeedLevel::INITIAL,
            track_kind: BgmTrackKind::MainLoop,
        };
        engine.start_main_bgm(SpeedLevel::INITIAL);
        Ok(engine)
    }

    fn start_main_bgm(&mut self, speed: SpeedLevel) {
        self.current_speed = speed;
        self.track_kind = BgmTrackKind::MainLoop;
        let _ = self
            .mixer
            .play_bgm_score(self.main_bgm.clone(), SequencerLoopMode::Infinite);
        self.apply_bgm_tempo();
    }

    fn start_jingle(&mut self, score: SongScore) {
        self.track_kind = BgmTrackKind::Jingle;
        self.mixer.set_bgm_tempo_scale(BgmTempoScale::NORMAL.get());
        let _ = self.mixer.play_bgm_score(score, SequencerLoopMode::OneShot);
    }

    fn apply_bgm_tempo(&mut self) {
        let scale = match self.track_kind {
            BgmTrackKind::MainLoop => BgmTempoScale::from_speed(self.current_speed),
            BgmTrackKind::Jingle => BgmTempoScale::NORMAL,
        };
        self.mixer.set_bgm_tempo_scale(scale.get());
    }

    /// 純粋状態機械から発生した音声イベントをディスパッチする。
    pub fn dispatch_cue(&mut self, cue: SoundCue) {
        match cue {
            SoundCue::SessionStarted { speed, kind } => {
                if kind == SessionStartKind::Restart {
                    self.mixer.stop_bus(MixerBus::Sfx, RESTART_SFX_FADE_FRAMES);
                    self.start_main_bgm(speed);
                    self.sfx.play_restart(&mut self.mixer);
                } else {
                    self.start_main_bgm(speed);
                }
            }
            SoundCue::TurnAccepted {
                dir,
                head_col,
                width,
            } => {
                self.sfx.play_turn(&mut self.mixer, dir, head_col, width);
            }
            SoundCue::PortalWrapped { dest_col, width } => {
                self.sfx.play_wrap_portal(&mut self.mixer, dest_col, width);
            }
            SoundCue::AppleEaten {
                apples,
                food_col,
                width,
            } => {
                self.sfx
                    .play_eat_apple(&mut self.mixer, apples, food_col, width);
            }
            SoundCue::SpeedUp { new_level } => {
                self.current_speed = new_level;
                self.apply_bgm_tempo();
                self.sfx.play_speed_up(&mut self.mixer, new_level);
            }
            SoundCue::MaxSpeedReached { level } => {
                self.current_speed = level;
                self.apply_bgm_tempo();
                self.sfx.play_max_speed_reached(&mut self.mixer);
            }
            SoundCue::PauseToggled { state } => match state {
                PauseState::Paused => {
                    self.sfx.play_pause_on(&mut self.mixer);
                    self.mixer.pause_bgm_sequencer();
                }
                PauseState::Running => {
                    self.sfx.play_pause_off(&mut self.mixer);
                    self.mixer.resume_bgm_sequencer();
                }
            },
            SoundCue::GameEnded { reason } => match reason {
                EndReason::Victory => {
                    let score = self.victory_jingle.clone();
                    self.start_jingle(score);
                    self.sfx.play_victory_sparkle(&mut self.mixer);
                }
                EndReason::WallCollision => {
                    let score = self.game_over_jingle.clone();
                    self.start_jingle(score);
                    self.sfx.play_wall_crash(&mut self.mixer);
                }
                EndReason::SelfCollision => {
                    let score = self.game_over_jingle.clone();
                    self.start_jingle(score);
                    self.sfx.play_self_bite(&mut self.mixer);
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
            self.sfx.play_unmute(&mut self.mixer);
        }
    }

    /// マスター音量を 1 ステップ下げる（ミュート状態は維持し、変化／下限で UI 音を鳴らす）。
    pub fn volume_down(&mut self) {
        let (next, outcome) = self.volume.try_step_down();
        self.volume = next;
        self.mixer.set_bus_gain(
            MixerBus::Master,
            (self.volume.as_percent() as f32) * VOLUME_PERCENT_SCALE,
        );
        match outcome {
            VolumeStepOutcome::Changed => self.sfx.play_volume_step(&mut self.mixer, self.volume),
            VolumeStepOutcome::AtLimit => self.sfx.play_volume_limit(&mut self.mixer),
        }
    }

    /// マスター音量を 1 ステップ上げる（ミュート状態は維持し、変化／上限で UI 音を鳴らす）。
    pub fn volume_up(&mut self) {
        let (next, outcome) = self.volume.try_step_up();
        self.volume = next;
        self.mixer.set_bus_gain(
            MixerBus::Master,
            (self.volume.as_percent() as f32) * VOLUME_PERCENT_SCALE,
        );
        match outcome {
            VolumeStepOutcome::Changed => self.sfx.play_volume_step(&mut self.mixer, self.volume),
            VolumeStepOutcome::AtLimit => self.sfx.play_volume_limit(&mut self.mixer),
        }
    }

    /// HUD 表示用の純粋音声ステータス値を返す。
    pub fn status_hud(&self) -> AudioStatusHud {
        AudioStatusHud::new(self.backend_label(), self.mute, self.volume)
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

    fn render_verify_chunk(&mut self, frames: usize, cap: usize, rendered_total: &mut usize) {
        let remaining = cap.saturating_sub(*rendered_total);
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
    let mut engine = GameAudioEngine::create_memory_verify(audio_cfg)?;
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
            engine.render_verify_chunk(
                VERIFY_CUE_FRAMES,
                MAX_VERIFY_LOOP_FRAMES,
                &mut total_frames,
            );
        } else if total_frames < VERIFY_WARM_WINDOW_FRAMES {
            engine.render_verify_chunk(
                VERIFY_IDLE_FRAMES,
                MAX_VERIFY_LOOP_FRAMES,
                &mut total_frames,
            );
        }
    });

    if matches!(
        session.phase(),
        PlayPhase::Ended(EndReason::Victory | EndReason::WallCollision | EndReason::SelfCollision)
    ) {
        engine.render_verify_chunk(
            VERIFY_END_JINGLE_FRAMES,
            MAX_VERIFY_TOTAL_FRAMES,
            &mut total_frames,
        );
    } else if total_frames == 0 {
        engine.render_verify_chunk(
            VERIFY_CUE_FRAMES,
            MAX_VERIFY_TOTAL_FRAMES,
            &mut total_frames,
        );
    }

    let samples = engine.stream.captured_device_samples();
    let mut peak = 0.0f32;
    let mut nonzero_samples = 0u64;
    let mut all_valid = !samples.is_empty();
    for &sample in samples {
        if !sample.is_finite() || !(-1.0f32..=1.0f32).contains(&sample) {
            all_valid = false;
            break;
        }
        if sample != 0.0f32 {
            nonzero_samples = nonzero_samples.saturating_add(1);
        }
        let abs = if sample < 0.0f32 { -sample } else { sample };
        if abs > peak {
            peak = abs;
        }
    }
    let peak_micro = (peak * PEAK_MICRO_SCALE) as u64;
    let waveform_ok = all_valid && peak > VERIFY_PEAK_THRESHOLD;

    Ok(AudioVerifySummary::new(
        engine.backend_label(),
        total_cues,
        total_frames as u64,
        nonzero_samples,
        peak_micro,
        waveform_ok,
    ))
}
