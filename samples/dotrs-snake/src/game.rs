use dotrs::System::Random;

use crate::domain::{
    AdvanceKind, ApplesEaten, BoardSize, CellCount, CellPos, EndReason, FoodState, InputScript,
    PauseState, PlayPhase, PlayerCommand, Score, SessionConfig, SessionStartKind, SnakeBody,
    SnakeLength, SnakeSegmentRole, SoundCue, SoundCueDrain, SoundCueQueue, SpeedLevel, StepOutcome,
    TickCount, TickInterval, TickLimit, TurnChange, TurnIntent, WallRule, WrapCrossed,
};

/// 描画層・テストへ公開する読み取り専用ゲームスナップショット（生プリミティブ露出ゼロ）。
#[derive(Clone, Copy)]
pub struct GameSnapshot<'a> {
    board_size: BoardSize,
    wall_rule: WallRule,
    snake: &'a SnakeBody,
    food: FoodState,
    phase: PlayPhase,
    apples: ApplesEaten,
    score: Score,
    speed: SpeedLevel,
    interval: TickInterval,
    ticks: TickCount,
}

impl<'a> GameSnapshot<'a> {
    pub const fn board_size(&self) -> BoardSize {
        self.board_size
    }

    pub const fn wall_rule(&self) -> WallRule {
        self.wall_rule
    }

    pub const fn food(&self) -> FoodState {
        self.food
    }

    pub const fn phase(&self) -> PlayPhase {
        self.phase
    }

    pub const fn apples(&self) -> ApplesEaten {
        self.apples
    }

    pub const fn score(&self) -> Score {
        self.score
    }

    pub const fn speed(&self) -> SpeedLevel {
        self.speed
    }

    pub const fn interval(&self) -> TickInterval {
        self.interval
    }

    pub const fn ticks(&self) -> TickCount {
        self.ticks
    }

    pub fn length(&self) -> SnakeLength {
        self.snake.length()
    }

    pub fn snake_role_at(&self, pos: CellPos) -> Option<SnakeSegmentRole> {
        self.snake.role_at(pos)
    }
}

/// 端末 I/O・オーディオ依存・時刻待機を持たない純粋スネークゲーム状態機械。
pub struct GameSession {
    config: SessionConfig,
    rng: Random,
    snake: SnakeBody,
    turn: TurnIntent,
    food: FoodState,
    phase: PlayPhase,
    apples: ApplesEaten,
    score: Score,
    speed: SpeedLevel,
    interval: TickInterval,
    ticks: TickCount,
    sound_cues: SoundCueQueue,
}

impl GameSession {
    pub fn new(config: SessionConfig) -> Self {
        Self::new_with_start_kind(config, SessionStartKind::Initial)
    }

    fn new_with_start_kind(config: SessionConfig, start_kind: SessionStartKind) -> Self {
        let mut rng = Random::from_seed(config.seed().get());
        let snake = SnakeBody::new_initial(config.board_size());
        let food = select_next_food(config.board_size(), &snake, &mut rng);
        let phase = match food {
            FoodState::Placed(_) => PlayPhase::Running,
            FoodState::BoardFull => PlayPhase::Ended(EndReason::Victory),
        };
        let mut sound_cues = SoundCueQueue::new();
        sound_cues.push(SoundCue::SessionStarted {
            speed: SpeedLevel::INITIAL,
            kind: start_kind,
        });
        if phase == PlayPhase::Ended(EndReason::Victory) {
            sound_cues.push(SoundCue::GameEnded {
                reason: EndReason::Victory,
            });
        }
        Self {
            config,
            rng,
            snake,
            turn: TurnIntent::new_initial(),
            food,
            phase,
            apples: ApplesEaten::ZERO,
            score: Score::ZERO,
            speed: SpeedLevel::INITIAL,
            interval: TickInterval::INITIAL,
            ticks: TickCount::ZERO,
            sound_cues,
        }
    }

    pub fn drain_sound_cues(&mut self) -> SoundCueDrain<'_> {
        self.sound_cues.drain()
    }

    pub fn snapshot(&self) -> GameSnapshot<'_> {
        GameSnapshot {
            board_size: self.config.board_size(),
            wall_rule: self.config.wall_rule(),
            snake: &self.snake,
            food: self.food,
            phase: self.phase,
            apples: self.apples,
            score: self.score,
            speed: self.speed,
            interval: self.interval,
            ticks: self.ticks,
        }
    }

    pub const fn phase(&self) -> PlayPhase {
        self.phase
    }

    pub const fn interval(&self) -> TickInterval {
        self.interval
    }

    pub fn apply_command(&mut self, command: PlayerCommand) {
        match command {
            PlayerCommand::Quit => {
                self.phase = PlayPhase::Ended(EndReason::UserQuit);
            }
            PlayerCommand::Restart => {
                *self = Self::new_with_start_kind(self.config, SessionStartKind::Restart);
            }
            PlayerCommand::TogglePause => match self.phase {
                PlayPhase::Running => {
                    self.phase = PlayPhase::Paused;
                    self.sound_cues.push(SoundCue::PauseToggled {
                        state: PauseState::Paused,
                    });
                }
                PlayPhase::Paused => {
                    self.phase = PlayPhase::Running;
                    self.sound_cues.push(SoundCue::PauseToggled {
                        state: PauseState::Running,
                    });
                }
                PlayPhase::Ended(_) => {}
            },
            PlayerCommand::Turn(dir) => {
                if self.phase == PlayPhase::Running
                    && let TurnChange::Changed(accepted) = self.turn.queue_turn(dir)
                {
                    self.sound_cues.push(SoundCue::TurnAccepted {
                        dir: accepted,
                        head_col: self.snake.head().col(),
                        width: self.config.board_size().width(),
                    });
                }
            }
            PlayerCommand::StayCourse => {}
        }
    }

    pub fn advance_tick(&mut self) {
        if self.phase != PlayPhase::Running {
            return;
        }
        let dir = self.turn.commit();
        let (next_pos, wrapped) = match self.snake.head().step_with_wrap_info(
            dir,
            self.config.board_size(),
            self.config.wall_rule(),
        ) {
            StepOutcome::BlockedByWall => {
                self.ticks = self.ticks.increment();
                self.phase = PlayPhase::Ended(EndReason::WallCollision);
                self.sound_cues.push(SoundCue::GameEnded {
                    reason: EndReason::WallCollision,
                });
                return;
            }
            StepOutcome::Moved { pos, wrapped } => (pos, wrapped),
        };

        let is_food = matches!(self.food, FoodState::Placed(pos) if pos == next_pos);
        if is_food {
            let prev_speed = self.speed;
            self.snake.advance(next_pos, AdvanceKind::Grow);
            self.apples = self.apples.increment();
            self.score = Score::from_apples(self.apples);
            self.speed = SpeedLevel::from_apples(self.apples);
            self.interval = TickInterval::from_speed(self.speed);
            self.ticks = self.ticks.increment();

            let width = self.config.board_size().width();
            if wrapped == WrapCrossed::Yes {
                self.sound_cues.push(SoundCue::PortalWrapped {
                    dest_col: next_pos.col(),
                    width,
                });
            }
            self.sound_cues.push(SoundCue::AppleEaten {
                apples: self.apples,
                food_col: next_pos.col(),
                width,
            });
            if self.speed > prev_speed {
                if self.speed == SpeedLevel::MAX {
                    self.sound_cues
                        .push(SoundCue::MaxSpeedReached { level: self.speed });
                } else {
                    self.sound_cues.push(SoundCue::SpeedUp {
                        new_level: self.speed,
                    });
                }
            }

            let next_food = select_next_food(self.config.board_size(), &self.snake, &mut self.rng);
            self.food = next_food;
            if next_food == FoodState::BoardFull {
                self.phase = PlayPhase::Ended(EndReason::Victory);
                self.sound_cues.push(SoundCue::GameEnded {
                    reason: EndReason::Victory,
                });
            }
            return;
        }

        if self.snake.would_collide(next_pos, AdvanceKind::MoveOnly) {
            self.ticks = self.ticks.increment();
            self.phase = PlayPhase::Ended(EndReason::SelfCollision);
            self.sound_cues.push(SoundCue::GameEnded {
                reason: EndReason::SelfCollision,
            });
            return;
        }

        self.snake.advance(next_pos, AdvanceKind::MoveOnly);
        self.ticks = self.ticks.increment();
        if wrapped == WrapCrossed::Yes {
            self.sound_cues.push(SoundCue::PortalWrapped {
                dest_col: next_pos.col(),
                width: self.config.board_size().width(),
            });
        }
    }

    pub fn run_headless(&mut self, script: Option<&InputScript>, tick_limit: TickLimit) {
        self.run_headless_with_observer(script, tick_limit, |_| {});
    }

    /// 各ステップ実行直後に観測クロージャを呼び出しながらヘッドレス実行する。
    pub fn run_headless_with_observer<F>(
        &mut self,
        script: Option<&InputScript>,
        tick_limit: TickLimit,
        mut observer: F,
    ) where
        F: FnMut(&mut Self),
    {
        observer(self);
        match script {
            Some(seq) => self.run_scripted(seq, tick_limit, &mut observer),
            None => self.run_straight(tick_limit, &mut observer),
        }
    }

    fn run_scripted<F>(&mut self, script: &InputScript, tick_limit: TickLimit, observer: &mut F)
    where
        F: FnMut(&mut Self),
    {
        for command in script.commands() {
            if matches!(self.phase, PlayPhase::Ended(_)) {
                return;
            }
            match command {
                PlayerCommand::Quit | PlayerCommand::TogglePause | PlayerCommand::Restart => {
                    self.apply_command(command);
                    observer(self);
                    if matches!(self.phase, PlayPhase::Ended(_)) {
                        return;
                    }
                }
                PlayerCommand::Turn(_) | PlayerCommand::StayCourse => {
                    if self.phase != PlayPhase::Running {
                        continue;
                    }
                    if self.ticks.has_reached(tick_limit) {
                        self.phase = PlayPhase::Ended(EndReason::TickLimitReached);
                        observer(self);
                        return;
                    }
                    self.apply_command(command);
                    self.advance_tick();
                    observer(self);
                    if matches!(self.phase, PlayPhase::Ended(_)) {
                        return;
                    }
                }
            }
        }
        if !matches!(self.phase, PlayPhase::Ended(_)) {
            self.phase = PlayPhase::Ended(EndReason::ScriptCompleted);
            observer(self);
        }
    }

    fn run_straight<F>(&mut self, tick_limit: TickLimit, observer: &mut F)
    where
        F: FnMut(&mut Self),
    {
        while !matches!(self.phase, PlayPhase::Ended(_)) {
            if self.ticks.has_reached(tick_limit) {
                self.phase = PlayPhase::Ended(EndReason::TickLimitReached);
                observer(self);
                return;
            }
            self.advance_tick();
            observer(self);
        }
    }
}

fn select_next_food(size: BoardSize, snake: &SnakeBody, rng: &mut Random) -> FoodState {
    let free_count = count_free_cells(size, snake);
    if free_count.is_zero() {
        return FoodState::BoardFull;
    }
    let Some(target_idx) = rng.try_next_i64(0, free_count.get() as i64) else {
        return FoodState::BoardFull;
    };
    let mut seen = 0i64;
    for pos in size.cells() {
        if !snake.contains(pos) {
            if seen == target_idx {
                return FoodState::Placed(pos);
            }
            seen = seen.saturating_add(1);
        }
    }
    FoodState::BoardFull
}

fn count_free_cells(size: BoardSize, snake: &SnakeBody) -> CellCount {
    let total = size.cell_count().get();
    let occupied = snake.length().get();
    CellCount::new(total.saturating_sub(occupied))
}
