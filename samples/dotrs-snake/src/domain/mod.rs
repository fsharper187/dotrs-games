pub use board::{
    AdvanceKind, BoardHeight, BoardSize, BoardWidth, CellCount, CellPos, ColIndex, Direction,
    FoodState, SnakeBody, SnakeLength, SnakeSegmentRole, StepOutcome, TurnChange, TurnIntent,
    WallRule, WrapCrossed,
};
pub use config::{
    AppConfig, CliFlag, DomainError, ExecutionMode, ExitOutcome, GlyphPalette, RenderStyle,
    SessionConfig,
};
pub use scoring::{
    ApplesEaten, EndReason, InputScript, PlayPhase, PlayerCommand, RngSeed, Score, SpeedLevel,
    TickCount, TickInterval, TickLimit,
};
pub use sound::{
    AudioBackendLabel, AudioConfig, AudioStatusHud, AudioVerifyMode, AudioVerifySummary,
    BgmTempoScale, MasterVolume, MuteState, PauseState, SessionStartKind, SoundCue, SoundCueDrain,
    SoundCueQueue, VolumeStepOutcome,
};

mod board;
mod config;
mod scoring;
mod sound;
