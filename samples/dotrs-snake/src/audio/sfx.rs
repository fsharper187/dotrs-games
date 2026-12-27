use dotrs_audio::{
    AudioError, AudioMixer, ChiptuneChannelMask, MixerBus, PatchId, VoicePlayParams,
    semitones_to_freq_ratio,
};

use super::patches;
use crate::domain::{ApplesEaten, BoardWidth, ColIndex, Direction, MasterVolume, SpeedLevel};

/// 効果音発音パラメータの関連定数群。
struct SfxMixSpec;

impl SfxMixSpec {
    const CENTER_PAN: f32 = 0.0f32;
    const PAN_LIMIT: f32 = 0.35f32;
    const PAN_SPAN: f32 = 0.70f32;

    const TURN_GAIN: f32 = 0.44f32;
    const TURN_PRIO: u8 = 70;

    const WRAP_GAIN: f32 = 0.72f32;
    const WRAP_PRIO: u8 = 135;

    const CRUNCH_GAIN: f32 = 0.56f32;
    const CRUNCH_PRIO: u8 = 155;
    const CHIME_GAIN: f32 = 0.80f32;
    const CHIME_PRIO: u8 = 160;
    const CHIME_STAGE_SEMITONES: f32 = 2.0f32;

    const SPEEDUP_GAIN: f32 = 0.84f32;
    const SPEEDUP_PRIO: u8 = 200;
    const SPEEDUP_LEVEL_SEMI_STEP: f32 = 0.5f32;

    const MAX_SPEED_GAIN: f32 = 0.92f32;
    const MAX_SPEED_PRIO: u8 = 225;

    const WALL_THUD_GAIN: f32 = 0.88f32;
    const WALL_BURST_GAIN: f32 = 0.84f32;
    const WALL_PRIO: u8 = 240;

    const SELF_ZAP_GAIN: f32 = 0.86f32;
    const SELF_ZAP_PRIO: u8 = 240;

    const VICTORY_GAIN: f32 = 0.90f32;
    const VICTORY_PRIO: u8 = 245;

    const UI_PAUSE_GAIN: f32 = 0.72f32;
    const UI_UNMUTE_GAIN: f32 = 0.68f32;
    const UI_VOL_STEP_GAIN: f32 = 0.64f32;
    const UI_VOL_LIMIT_GAIN: f32 = 0.58f32;
    const UI_RESTART_GAIN: f32 = 0.78f32;
    const UI_VOL_PITCH_SPAN_SEMI: f32 = 12.0f32;
    const UI_VOL_PERCENT_DIV: f32 = 100.0f32;
    const UI_PRIO: u8 = 250;
}

/// 全 19 個の完全固有 8-bit 効果音 `PatchId` を保持するバンク。
pub struct SfxBank {
    turn_up: PatchId,
    turn_down: PatchId,
    turn_left: PatchId,
    turn_right: PatchId,
    wrap_portal: PatchId,
    eat_apple_crunch: PatchId,
    eat_apple_chime: PatchId,
    speed_up: PatchId,
    max_speed_reached: PatchId,
    wall_crash_thud: PatchId,
    wall_crash_burst: PatchId,
    self_bite_zap: PatchId,
    victory_sparkle: PatchId,
    ui_pause_on: PatchId,
    ui_pause_off: PatchId,
    ui_unmute: PatchId,
    ui_volume_step: PatchId,
    ui_volume_limit: PatchId,
    ui_restart: PatchId,
}

impl SfxBank {
    /// ミキサ初期化時に全 19 パッチを事前登録する。
    pub fn register_all(mixer: &mut AudioMixer) -> Result<Self, AudioError> {
        Ok(Self {
            turn_up: mixer.register_patch(patches::build_turn_up_patch())?,
            turn_down: mixer.register_patch(patches::build_turn_down_patch())?,
            turn_left: mixer.register_patch(patches::build_turn_left_patch())?,
            turn_right: mixer.register_patch(patches::build_turn_right_patch())?,
            wrap_portal: mixer.register_patch(patches::build_wrap_portal_patch())?,
            eat_apple_crunch: mixer.register_patch(patches::build_eat_apple_crunch_patch())?,
            eat_apple_chime: mixer.register_patch(patches::build_eat_apple_chime_patch())?,
            speed_up: mixer.register_patch(patches::build_speed_up_patch())?,
            max_speed_reached: mixer.register_patch(patches::build_max_speed_reached_patch())?,
            wall_crash_thud: mixer.register_patch(patches::build_wall_crash_thud_patch())?,
            wall_crash_burst: mixer.register_patch(patches::build_wall_crash_burst_patch())?,
            self_bite_zap: mixer.register_patch(patches::build_self_bite_zap_patch())?,
            victory_sparkle: mixer.register_patch(patches::build_victory_sparkle_patch())?,
            ui_pause_on: mixer.register_patch(patches::build_ui_pause_on_patch())?,
            ui_pause_off: mixer.register_patch(patches::build_ui_pause_off_patch())?,
            ui_unmute: mixer.register_patch(patches::build_ui_unmute_patch())?,
            ui_volume_step: mixer.register_patch(patches::build_ui_volume_step_patch())?,
            ui_volume_limit: mixer.register_patch(patches::build_ui_volume_limit_patch())?,
            ui_restart: mixer.register_patch(patches::build_ui_restart_patch())?,
        })
    }

    pub fn play_turn(
        &self,
        mixer: &mut AudioMixer,
        dir: Direction,
        head_col: ColIndex,
        width: BoardWidth,
    ) {
        let patch = match dir {
            Direction::Up => self.turn_up,
            Direction::Down => self.turn_down,
            Direction::Left => self.turn_left,
            Direction::Right => self.turn_right,
        };
        let pan = calc_column_pan(head_col, width);
        let params = sfx_params(SfxMixSpec::TURN_GAIN, SfxMixSpec::TURN_PRIO).with_pan(pan);
        let _ = mixer.play_patch(patch, params);
    }

    pub fn play_wrap_portal(&self, mixer: &mut AudioMixer, dest_col: ColIndex, width: BoardWidth) {
        let pan = calc_column_pan(dest_col, width);
        let params = sfx_params(SfxMixSpec::WRAP_GAIN, SfxMixSpec::WRAP_PRIO).with_pan(pan);
        let _ = mixer.play_patch(self.wrap_portal, params);
    }

    pub fn play_eat_apple(
        &self,
        mixer: &mut AudioMixer,
        apples: ApplesEaten,
        food_col: ColIndex,
        width: BoardWidth,
    ) {
        let pan = calc_column_pan(food_col, width);
        let crunch_params =
            sfx_params(SfxMixSpec::CRUNCH_GAIN, SfxMixSpec::CRUNCH_PRIO).with_pan(pan);
        let _ = mixer.play_patch(self.eat_apple_crunch, crunch_params);

        let stage = match apples
            .get()
            .saturating_sub(1)
            .checked_rem(ApplesEaten::PER_SPEEDUP)
        {
            Some(rem) => rem as f32,
            None => 0.0f32,
        };
        let pitch = semitones_to_freq_ratio(stage * SfxMixSpec::CHIME_STAGE_SEMITONES);
        let chime_params = sfx_params(SfxMixSpec::CHIME_GAIN, SfxMixSpec::CHIME_PRIO)
            .with_pan(pan)
            .with_pitch_scale(pitch)
            .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
        let _ = mixer.play_patch(self.eat_apple_chime, chime_params);
    }

    pub fn play_speed_up(&self, mixer: &mut AudioMixer, new_level: SpeedLevel) {
        let steps = new_level.get().saturating_sub(SpeedLevel::INITIAL.get()) as f32;
        let pitch = semitones_to_freq_ratio(steps * SfxMixSpec::SPEEDUP_LEVEL_SEMI_STEP);
        let params = sfx_params(SfxMixSpec::SPEEDUP_GAIN, SfxMixSpec::SPEEDUP_PRIO)
            .with_pitch_scale(pitch)
            .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
        let _ = mixer.play_patch(self.speed_up, params);
    }

    pub fn play_max_speed_reached(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxMixSpec::MAX_SPEED_GAIN, SfxMixSpec::MAX_SPEED_PRIO)
            .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
        let _ = mixer.play_patch(self.max_speed_reached, params);
    }

    pub fn play_wall_crash(&self, mixer: &mut AudioMixer) {
        let thud_params = sfx_params(SfxMixSpec::WALL_THUD_GAIN, SfxMixSpec::WALL_PRIO);
        let burst_params = sfx_params(SfxMixSpec::WALL_BURST_GAIN, SfxMixSpec::WALL_PRIO);
        let _ = mixer.play_patch(self.wall_crash_thud, thud_params);
        let _ = mixer.play_patch(self.wall_crash_burst, burst_params);
    }

    pub fn play_self_bite(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxMixSpec::SELF_ZAP_GAIN, SfxMixSpec::SELF_ZAP_PRIO);
        let _ = mixer.play_patch(self.self_bite_zap, params);
    }

    pub fn play_victory_sparkle(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxMixSpec::VICTORY_GAIN, SfxMixSpec::VICTORY_PRIO);
        let _ = mixer.play_patch(self.victory_sparkle, params);
    }

    pub fn play_pause_on(&self, mixer: &mut AudioMixer) {
        let params = ui_params(SfxMixSpec::UI_PAUSE_GAIN, SfxMixSpec::UI_PRIO);
        let _ = mixer.play_patch(self.ui_pause_on, params);
    }

    pub fn play_pause_off(&self, mixer: &mut AudioMixer) {
        let params = ui_params(SfxMixSpec::UI_PAUSE_GAIN, SfxMixSpec::UI_PRIO);
        let _ = mixer.play_patch(self.ui_pause_off, params);
    }

    pub fn play_unmute(&self, mixer: &mut AudioMixer) {
        let params = ui_params(SfxMixSpec::UI_UNMUTE_GAIN, SfxMixSpec::UI_PRIO);
        let _ = mixer.play_patch(self.ui_unmute, params);
    }

    pub fn play_volume_step(&self, mixer: &mut AudioMixer, volume: MasterVolume) {
        let ratio = (volume.as_percent() as f32) / SfxMixSpec::UI_VOL_PERCENT_DIV;
        let pitch = semitones_to_freq_ratio(ratio * SfxMixSpec::UI_VOL_PITCH_SPAN_SEMI);
        let params =
            ui_params(SfxMixSpec::UI_VOL_STEP_GAIN, SfxMixSpec::UI_PRIO).with_pitch_scale(pitch);
        let _ = mixer.play_patch(self.ui_volume_step, params);
    }

    pub fn play_volume_limit(&self, mixer: &mut AudioMixer) {
        let params = ui_params(SfxMixSpec::UI_VOL_LIMIT_GAIN, SfxMixSpec::UI_PRIO);
        let _ = mixer.play_patch(self.ui_volume_limit, params);
    }

    pub fn play_restart(&self, mixer: &mut AudioMixer) {
        let params = ui_params(SfxMixSpec::UI_RESTART_GAIN, SfxMixSpec::UI_PRIO);
        let _ = mixer.play_patch(self.ui_restart, params);
    }
}

fn calc_column_pan(col: ColIndex, width: BoardWidth) -> f32 {
    let span = width.get().saturating_sub(1);
    if span == 0 {
        return SfxMixSpec::CENTER_PAN;
    }
    let ratio = (col.get() as f32) / (span as f32);
    -SfxMixSpec::PAN_LIMIT + ratio * SfxMixSpec::PAN_SPAN
}

fn sfx_params(gain: f32, priority: u8) -> VoicePlayParams {
    VoicePlayParams::new()
        .with_bus(MixerBus::Sfx)
        .with_gain(gain)
        .with_priority(priority)
}

fn ui_params(gain: f32, priority: u8) -> VoicePlayParams {
    VoicePlayParams::new()
        .with_bus(MixerBus::Ui)
        .with_gain(gain)
        .with_priority(priority)
}
