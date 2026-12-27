use alloc::string::String;
use core::fmt;

use super::board::{BoardWidth, ColIndex, Direction};
use super::config::{CliFlag, DomainError};
use super::scoring::{ApplesEaten, EndReason, SpeedLevel};

/// 音量ステップ操作の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeStepOutcome {
    Changed,
    AtLimit,
}

/// マスター音量パーセント（`MIN..=MAX`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MasterVolume(u8);

impl MasterVolume {
    pub const MIN: u8 = 0;
    pub const MAX: u8 = 100;
    pub const DEFAULT: u8 = 80;
    pub const STEP: u8 = 5;
    pub const INITIAL: Self = Self(Self::DEFAULT);

    pub const fn create(percent: u8) -> Result<Self, DomainError> {
        if percent > Self::MAX {
            Err(DomainError::VolumeOutOfRange(percent))
        } else {
            Ok(Self(percent))
        }
    }

    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        let value = raw.parse::<u8>().map_err(|_| DomainError::InvalidNumber {
            option: CliFlag::VOLUME,
            raw: String::from(raw),
        })?;
        Self::create(value)
    }

    pub const fn try_step_up(self) -> (Self, VolumeStepOutcome) {
        let next = self.0.saturating_add(Self::STEP);
        let clamped = if next > Self::MAX { Self::MAX } else { next };
        if clamped == self.0 {
            (self, VolumeStepOutcome::AtLimit)
        } else {
            (Self(clamped), VolumeStepOutcome::Changed)
        }
    }

    pub const fn try_step_down(self) -> (Self, VolumeStepOutcome) {
        let next = self.0.saturating_sub(Self::STEP);
        let clamped = if next < Self::MIN { Self::MIN } else { next };
        if clamped == self.0 {
            (self, VolumeStepOutcome::AtLimit)
        } else {
            (Self(clamped), VolumeStepOutcome::Changed)
        }
    }

    pub const fn as_percent(self) -> u8 {
        self.0
    }
}

impl fmt::Display for MasterVolume {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// マスターミュート状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MuteState {
    Unmuted,
    Muted,
}

impl MuteState {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Unmuted => Self::Muted,
            Self::Muted => Self::Unmuted,
        }
    }

    pub const fn is_muted(self) -> bool {
        matches!(self, Self::Muted)
    }
}

/// ヘッドレス音声検証モード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioVerifyMode {
    Disabled,
    MemoryVerify,
}

/// 音声起動設定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioConfig {
    volume: MasterVolume,
    initial_mute: MuteState,
    verify_mode: AudioVerifyMode,
}

impl AudioConfig {
    pub const fn new(
        volume: MasterVolume,
        initial_mute: MuteState,
        verify_mode: AudioVerifyMode,
    ) -> Self {
        Self {
            volume,
            initial_mute,
            verify_mode,
        }
    }

    pub const fn volume(self) -> MasterVolume {
        self.volume
    }

    pub const fn initial_mute(self) -> MuteState {
        self.initial_mute
    }

    pub const fn verify_mode(self) -> AudioVerifyMode {
        self.verify_mode
    }
}

/// `SpeedLevel` に連動するメイン BGM テンポ倍率（ピッチ不変）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BgmTempoScale(f32);

impl BgmTempoScale {
    pub const BASE_RATIO: f32 = 1.00f32;
    pub const STEP_PER_LEVEL: f32 = 0.04f32;
    pub const MAX_RATIO: f32 = 1.36f32;
    pub const NORMAL: Self = Self(Self::BASE_RATIO);

    pub const fn from_speed(level: SpeedLevel) -> Self {
        let steps = level.get().saturating_sub(SpeedLevel::INITIAL.get()) as f32;
        let scaled = Self::BASE_RATIO + steps * Self::STEP_PER_LEVEL;
        if scaled > Self::MAX_RATIO {
            Self(Self::MAX_RATIO)
        } else {
            Self(scaled)
        }
    }

    pub const fn get(self) -> f32 {
        self.0
    }
}

/// セッション開始種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionStartKind {
    Initial,
    Restart,
}

/// 一時停止切替の遷移先状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseState {
    Running,
    Paused,
}

/// 純粋状態機械から音声層へ渡されるイベント種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCue {
    SessionStarted {
        speed: SpeedLevel,
        kind: SessionStartKind,
    },
    TurnAccepted {
        dir: Direction,
        head_col: ColIndex,
        width: BoardWidth,
    },
    PortalWrapped {
        dest_col: ColIndex,
        width: BoardWidth,
    },
    AppleEaten {
        apples: ApplesEaten,
        food_col: ColIndex,
        width: BoardWidth,
    },
    SpeedUp {
        new_level: SpeedLevel,
    },
    MaxSpeedReached {
        level: SpeedLevel,
    },
    PauseToggled {
        state: PauseState,
    },
    GameEnded {
        reason: EndReason,
    },
}

/// ヒープ確保ゼロ・直接添字ゼロの固定長音声イベントキュー。
#[derive(Clone, Copy, Debug)]
pub struct SoundCueQueue {
    slots: [Option<SoundCue>; Self::CAPACITY],
    len: usize,
}

impl SoundCueQueue {
    pub const CAPACITY: usize = 16;

    pub const fn new() -> Self {
        Self {
            slots: [None; Self::CAPACITY],
            len: 0,
        }
    }

    pub fn push(&mut self, cue: SoundCue) {
        if let Some(slot) = self.slots.get_mut(self.len) {
            *slot = Some(cue);
            self.len = self.len.saturating_add(1);
        }
    }

    pub fn drain(&mut self) -> SoundCueDrain<'_> {
        self.len = 0;
        SoundCueDrain {
            iter: self.slots.iter_mut(),
        }
    }
}

/// `SoundCueQueue` から全イベントを取り出すイテレータ。
pub struct SoundCueDrain<'a> {
    iter: core::slice::IterMut<'a, Option<SoundCue>>,
}

impl Iterator for SoundCueDrain<'_> {
    type Item = SoundCue;

    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.iter.by_ref() {
            if let Some(cue) = slot.take() {
                return Some(cue);
            }
        }
        None
    }
}

/// `render.rs` を `dotrs-audio` 非依存に保つためのバックエンド表示ラベル。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioBackendLabel {
    Wasapi,
    Pulse,
    Alsa,
    Memory,
    NoDevice,
    #[allow(dead_code)]
    Disabled,
}

impl AudioBackendLabel {
    pub const TAG_WASAPI: &'static str = "WASAPI";
    pub const TAG_PULSE: &'static str = "PULSE";
    pub const TAG_ALSA: &'static str = "ALSA";
    pub const TAG_MEMORY: &'static str = "MEM";
    pub const TAG_MEMORY_KEY: &'static str = "Memory";
    pub const TAG_NO_DEVICE: &'static str = "No Device";
    pub const TAG_DISABLED: &'static str = "Disabled";

    pub const fn hud_tag(self) -> &'static str {
        match self {
            Self::Wasapi => Self::TAG_WASAPI,
            Self::Pulse => Self::TAG_PULSE,
            Self::Alsa => Self::TAG_ALSA,
            Self::Memory => Self::TAG_MEMORY,
            Self::NoDevice => Self::TAG_NO_DEVICE,
            Self::Disabled => Self::TAG_DISABLED,
        }
    }

    pub const fn verify_tag(self) -> &'static str {
        match self {
            Self::Memory => Self::TAG_MEMORY_KEY,
            _ => self.hud_tag(),
        }
    }
}

/// 対話 HUD 表示用の純粋音声ステータス値型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioStatusHud {
    backend: AudioBackendLabel,
    mute: MuteState,
    volume: MasterVolume,
}

impl AudioStatusHud {
    pub const fn new(backend: AudioBackendLabel, mute: MuteState, volume: MasterVolume) -> Self {
        Self {
            backend,
            mute,
            volume,
        }
    }

    pub const fn backend(self) -> AudioBackendLabel {
        self.backend
    }

    pub const fn mute(self) -> MuteState {
        self.mute
    }

    pub const fn volume(self) -> MasterVolume {
        self.volume
    }
}

/// `--headless --audio-verify` 検証出力用の純粋サマリ値型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioVerifySummary {
    backend: AudioBackendLabel,
    cues: u64,
    frames: u64,
    nonzero_samples: u64,
    peak_micro: u64,
    waveform_ok: bool,
}

impl AudioVerifySummary {
    pub const fn new(
        backend: AudioBackendLabel,
        cues: u64,
        frames: u64,
        nonzero_samples: u64,
        peak_micro: u64,
        waveform_ok: bool,
    ) -> Self {
        Self {
            backend,
            cues,
            frames,
            nonzero_samples,
            peak_micro,
            waveform_ok,
        }
    }

    pub const fn backend(self) -> AudioBackendLabel {
        self.backend
    }

    pub const fn cues(self) -> u64 {
        self.cues
    }

    pub const fn frames(self) -> u64 {
        self.frames
    }

    pub const fn nonzero_samples(self) -> u64 {
        self.nonzero_samples
    }

    pub const fn peak_micro(self) -> u64 {
        self.peak_micro
    }

    pub const fn waveform_ok(self) -> bool {
        self.waveform_ok
    }
}
