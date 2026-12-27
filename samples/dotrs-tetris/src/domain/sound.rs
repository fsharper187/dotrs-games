use alloc::string::String;
use core::fmt;

use super::config::{CliFlag, DomainError};
use super::space::{BoardHeight, BoardWidth};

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

    pub const fn step_up(self) -> Self {
        let next = self.0.saturating_add(Self::STEP);
        if next > Self::MAX {
            Self(Self::MAX)
        } else {
            Self(next)
        }
    }

    pub const fn step_down(self) -> Self {
        let next = self.0.saturating_sub(Self::STEP);
        if next < Self::MIN {
            Self(Self::MIN)
        } else {
            Self(next)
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
    #[allow(dead_code)]
    pub const DEFAULT: Self = Self {
        volume: MasterVolume::INITIAL,
        initial_mute: MuteState::Unmuted,
        verify_mode: AudioVerifyMode::Disabled,
    };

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

/// 高積みピンチ状態（2 行ヒステリシス付き）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DangerState {
    Normal,
    Critical,
}

impl DangerState {
    pub const ENTER_TOP_MARGIN: u16 = 4;
    pub const EXIT_TOP_MARGIN: u16 = 6;

    pub const fn evaluate(self, occupied_height: u16, board_height: BoardHeight) -> Self {
        let height = board_height.get();
        let enter_threshold = height.saturating_sub(Self::ENTER_TOP_MARGIN);
        let exit_threshold = height.saturating_sub(Self::EXIT_TOP_MARGIN);
        match self {
            Self::Normal => {
                if occupied_height >= enter_threshold {
                    Self::Critical
                } else {
                    Self::Normal
                }
            }
            Self::Critical => {
                if occupied_height <= exit_threshold {
                    Self::Normal
                } else {
                    Self::Critical
                }
            }
        }
    }

    pub const fn is_critical(self) -> bool {
        matches!(self, Self::Critical)
    }
}

/// 純粋状態機械から音声層へ渡されるイベント種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCue {
    SessionStarted {
        level: super::rules::SpeedLevel,
    },
    MoveHorizontal {
        col: super::space::ColIndex,
        width: BoardWidth,
    },
    Rotate {
        wall_kick: bool,
        t_spin_ready: bool,
    },
    SoftDropStep,
    HardDrop {
        distance: super::space::DropDistance,
    },
    PieceLanded,
    PieceLocked,
    HoldSwap,
    HoldRejected,
    LineClear {
        kind: super::rules::ClearKind,
        b2b: super::rules::BackToBackState,
        combo: super::rules::ComboState,
        perfect_clear: bool,
    },
    LevelUp {
        new_level: super::rules::SpeedLevel,
    },
    DangerChanged {
        state: DangerState,
    },
    PauseToggled {
        paused: bool,
    },
    GameEnded {
        reason: super::rules::EndReason,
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
    danger: DangerState,
}

impl AudioStatusHud {
    pub const fn new(
        backend: AudioBackendLabel,
        mute: MuteState,
        volume: MasterVolume,
        danger: DangerState,
    ) -> Self {
        Self {
            backend,
            mute,
            volume,
            danger,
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

    pub const fn danger(self) -> DangerState {
        self.danger
    }
}

/// `--headless --audio-verify` 検証出力用の純粋サマリ値型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioVerifySummary {
    backend: AudioBackendLabel,
    cues: u64,
    frames: u64,
    waveform_ok: bool,
}

impl AudioVerifySummary {
    pub const fn new(
        backend: AudioBackendLabel,
        cues: u64,
        frames: u64,
        waveform_ok: bool,
    ) -> Self {
        Self {
            backend,
            cues,
            frames,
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

    pub const fn waveform_ok(self) -> bool {
        self.waveform_ok
    }
}
