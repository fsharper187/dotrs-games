pub use config::{
    AppConfig, CliFlag, DomainError, ExecutionMode, ExitOutcome, GlyphPalette, InputScript,
    PlayerCommand, RenderStyle, ScriptCommand, SessionConfig,
};
pub use rules::{
    ActionNotice, BackToBackState, BoardOccupancy, ClearKind, ComboState, ContactState,
    DifficultClear, EndReason, FrameInterval, GameMode, GroundState, HoldPermission, HoldSlot,
    LastActionKind, LineClearCount, LinesCleared, PlayPhase, RngSeed, Score, SpeedLevel,
    SprintProgress, TSpinFlag, TargetLines, TickCount, TickLimit, TickStepOutcome,
};
pub use sound::{
    AudioBackendLabel, AudioConfig, AudioStatusHud, AudioVerifyMode, AudioVerifySummary,
    DangerState, MasterVolume, MuteState, SoundCue, SoundCueDrain, SoundCueQueue,
};
pub use space::{
    AnchorPos, BoardHeight, BoardSize, BoardWidth, CellOffset, CellPos, ColIndex, DropDistance,
    HorizontalDir, KickOffset, TotalRows, VisibilityZone,
};

mod config;
mod rules;
mod sound;
mod space;
