use dotrs_audio::{
    AdsrConfig, AudioError, AudioMixer, BiquadMode, ChiptuneChannelMask, EnvelopeCurve,
    FilterSweepConfig, MixerBus, PatchId, PitchEnvelopeConfig, SfxPatchBuilder, SynthPatch,
    SynthWaveform, VoicePlayParams, WaveformQuality, semitones_to_freq_ratio,
};

use crate::domain::{
    BackToBackState, BoardWidth, ClearKind, ColIndex, ComboState, DifficultClear, DropDistance,
};

/// 8-bit 効果音レシピおよび動的再生パラメータの関連定数群。
struct SfxSpec;

impl SfxSpec {
    // 共通エンベロープ比率
    const ATTACK_SHORT: f32 = 0.002f32;
    const ATTACK_MED: f32 = 0.004f32;
    const ZERO_SECS: f32 = 0.0f32;
    const SUSTAIN_ZERO: f32 = 0.0f32;
    const SUSTAIN_LOW: f32 = 0.30f32;
    const SUSTAIN_MID: f32 = 0.55f32;
    const SUSTAIN_HIGH: f32 = 0.75f32;
    const FILTER_Q_BRIGHT: f32 = 1.4f32;
    const FILTER_Q_NOISE: f32 = 1.1f32;
    const FULL_GAIN: f32 = 1.0f32;

    // デューティ比
    const DUTY_12_5: f32 = 0.125f32;
    const DUTY_25: f32 = 0.25f32;
    const DUTY_50: f32 = 0.50f32;

    // 左右移動
    const MOVE_FREQ_HZ: f32 = 740.0f32;
    const MOVE_DUR_SECS: f32 = 0.032f32;
    const MOVE_GAIN: f32 = 0.42f32;
    const MOVE_PRIO: u8 = 64;
    const MOVE_PAN_LIMIT: f32 = 0.35f32;
    const MOVE_PAN_SPAN: f32 = 0.70f32;
    const CENTER_PAN: f32 = 0.0f32;

    // 回転 / 壁蹴り / T-Spin スロットイン
    const ROT_FREQ_HZ: f32 = 520.0f32;
    const ROT_STEP_SEMI: f32 = 5.0f32;
    const ROT_STEP_AT_SECS: f32 = 0.024f32;
    const ROT_DUR_SECS: f32 = 0.065f32;
    const ROT_GAIN: f32 = 0.58f32;
    const ROT_PRIO: u8 = 96;
    const ROT_KICK_PITCH_SCALE: f32 = 1.12f32;
    const TSPIN_READY_FREQ_HZ: f32 = 1_174.66f32;
    const TSPIN_READY_STEP_SEMI: f32 = 7.0f32;
    const TSPIN_READY_STEP_AT_SECS: f32 = 0.036f32;
    const TSPIN_READY_DUR_SECS: f32 = 0.11f32;
    const TSPIN_READY_GAIN: f32 = 0.72f32;
    const TSPIN_READY_PRIO: u8 = 150;

    // ソフトドロップ
    const SOFT_DROP_FREQ_HZ: f32 = 240.0f32;
    const SOFT_DROP_STEP_SEMI: f32 = -3.0f32;
    const SOFT_DROP_STEP_AT_SECS: f32 = 0.012f32;
    const SOFT_DROP_DUR_SECS: f32 = 0.028f32;
    const SOFT_DROP_GAIN: f32 = 0.36f32;
    const SOFT_DROP_PRIO: u8 = 48;

    // ハードドロップ
    const HARD_SWEEP_START_HZ: f32 = 980.0f32;
    const HARD_SWEEP_END_SEMI: f32 = -31.38f32;
    const HARD_SWEEP_DUR_SECS: f32 = 0.075f32;
    const HARD_IMPACT_PUNCH_HZ: f32 = 125.0f32;
    const HARD_IMPACT_CUTOFF_HZ: f32 = 720.0f32;
    const HARD_IMPACT_DUR_SECS: f32 = 0.13f32;
    const HARD_GAIN_MIN: f32 = 0.70f32;
    const HARD_GAIN_MAX: f32 = 0.88f32;
    const HARD_GAIN_DIST_SCALE: f32 = 0.009f32;
    const HARD_PRIO: u8 = 140;

    // 自然接地 / 通常ロック
    const LAND_FREQ_HZ: f32 = 190.0f32;
    const LAND_DUR_SECS: f32 = 0.035f32;
    const LAND_GAIN: f32 = 0.32f32;
    const LAND_PRIO: u8 = 80;
    const LOCK_TONE_FREQ_HZ: f32 = 310.0f32;
    const LOCK_TONE_STEP_SEMI: f32 = -12.0f32;
    const LOCK_TONE_STEP_AT_SECS: f32 = 0.020f32;
    const LOCK_DUR_SECS: f32 = 0.055f32;
    const LOCK_NOISE_START_CUT_HZ: f32 = 1_600.0f32;
    const LOCK_NOISE_END_CUT_HZ: f32 = 420.0f32;
    const LOCK_GAIN: f32 = 0.52f32;
    const LOCK_NOISE_GAIN: f32 = 0.34f32;
    const LOCK_PRIO: u8 = 110;

    // ホールド成功 / 拒否
    const HOLD_OK_FREQ_HZ: f32 = 440.0f32;
    const HOLD_OK_SWEEP_SEMI: f32 = 12.0f32;
    const HOLD_OK_DUR_SECS: f32 = 0.085f32;
    const HOLD_OK_GAIN: f32 = 0.58f32;
    const HOLD_NG_FREQ_HZ: f32 = 185.0f32;
    const HOLD_NG_STEP_SEMI: f32 = -2.0f32;
    const HOLD_NG_STEP_AT_SECS: f32 = 0.042f32;
    const HOLD_NG_DUR_SECS: f32 = 0.095f32;
    const HOLD_NG_GAIN: f32 = 0.50f32;
    const HOLD_PRIO: u8 = 120;

    // 1〜3 列消去
    const SINGLE_FREQ_HZ: f32 = 523.25f32;
    const SINGLE_STEP_SEMI: f32 = 4.0f32;
    const SINGLE_DUR_SECS: f32 = 0.16f32;
    const SINGLE_GAIN: f32 = 0.78f32;

    const DOUBLE_FREQ_HZ: f32 = 587.33f32;
    const DOUBLE_STEP_SEMI: f32 = 7.0f32;
    const DOUBLE_DUR_SECS: f32 = 0.21f32;
    const DOUBLE_GAIN: f32 = 0.82f32;

    const TRIPLE_FREQ_HZ: f32 = 659.25f32;
    const TRIPLE_SWEEP_SEMI: f32 = 12.0f32;
    const TRIPLE_STEP_SEMI: f32 = 5.0f32;
    const TRIPLE_DUR_SECS: f32 = 0.26f32;
    const TRIPLE_GAIN: f32 = 0.86f32;
    const CLEAR_PRIO: u8 = 170;

    // 4 列消去 Quad（テトリス消し）
    const QUAD_FREQ_HZ: f32 = 523.25f32;
    const QUAD_SWEEP_SEMI: f32 = 19.0f32;
    const QUAD_STEP_SEMI: f32 = 7.0f32;
    const QUAD_VIB_RATE_HZ: f32 = 18.0f32;
    const QUAD_VIB_DEPTH_SEMI: f32 = 0.35f32;
    const QUAD_DUR_SECS: f32 = 0.42f32;
    const QUAD_NOISE_START_CUT_HZ: f32 = 2_400.0f32;
    const QUAD_NOISE_END_CUT_HZ: f32 = 900.0f32;
    const QUAD_NOISE_DUR_SECS: f32 = 0.24f32;
    const QUAD_GAIN: f32 = 0.95f32;
    const QUAD_NOISE_GAIN: f32 = 0.65f32;
    const QUAD_PRIO: u8 = 220;

    // T-Spin 消去
    const TSPIN_CLEAR_FREQ_HZ: f32 = 783.99f32;
    const TSPIN_CLEAR_STEP_SEMI: f32 = 9.0f32;
    const TSPIN_CLEAR_DUR_SECS: f32 = 0.34f32;
    const TSPIN_NOISE_START_CUT_HZ: f32 = 3_000.0f32;
    const TSPIN_NOISE_END_CUT_HZ: f32 = 1_100.0f32;
    const TSPIN_NOISE_DUR_SECS: f32 = 0.22f32;
    const TSPIN_CLEAR_GAIN: f32 = 0.92f32;
    const TSPIN_NOISE_GAIN: f32 = 0.56f32;
    const TSPIN_SCALE_ZERO: f32 = 1.00f32;
    const TSPIN_SCALE_SINGLE: f32 = 1.12f32;
    const TSPIN_SCALE_DOUBLE: f32 = 1.26f32;
    const TSPIN_SCALE_TRIPLE: f32 = 1.41f32;
    const TSPIN_CLEAR_PRIO: u8 = 225;

    // REN コンボ / B2B / 全消し付加演出
    const COMBO_FREQ_HZ: f32 = 659.25f32;
    const COMBO_STEP_SEMI: f32 = 4.0f32;
    const COMBO_DUR_SECS: f32 = 0.14f32;
    const COMBO_MAX_SEMITONES: u16 = 12;
    const COMBO_GAIN: f32 = 0.68f32;
    const COMBO_PRIO: u8 = 200;

    const B2B_FREQ_HZ: f32 = 1_567.98f32;
    const B2B_STEP_SEMI: f32 = 12.0f32;
    const B2B_DUR_SECS: f32 = 0.18f32;
    const B2B_GAIN: f32 = 0.72f32;
    const B2B_PRIO: u8 = 215;

    const PC_FREQ_HZ: f32 = 523.25f32;
    const PC_SWEEP_SEMI: f32 = 24.0f32;
    const PC_STEP_SEMI: f32 = 12.0f32;
    const PC_VIB_RATE_HZ: f32 = 16.0f32;
    const PC_VIB_DEPTH_SEMI: f32 = 0.40f32;
    const PC_DUR_SECS: f32 = 0.55f32;
    const PC_GAIN: f32 = 0.90f32;
    const PC_PRIO: u8 = 240;

    // レベルアップ / ピンチ警告
    const LEVEL_UP_FREQ_HZ: f32 = 523.25f32;
    const LEVEL_UP_SWEEP_SEMI: f32 = 12.0f32;
    const LEVEL_UP_DUR_SECS: f32 = 0.30f32;
    const LEVEL_UP_GAIN: f32 = 0.85f32;
    const LEVEL_UP_PRIO: u8 = 210;

    const DANGER_FREQ_HZ: f32 = 780.0f32;
    const DANGER_MOD_HZ: f32 = 14.0f32;
    const DANGER_DUR_SECS: f32 = 0.24f32;
    const DANGER_GAIN: f32 = 0.76f32;
    const DANGER_PRIO: u8 = 190;

    // UI バス（ポーズ / 再開 / ミュート解除）
    const PAUSE_ON_FREQ_HZ: f32 = 659.25f32;
    const PAUSE_ON_STEP_SEMI: f32 = 7.0f32;
    const PAUSE_ON_DUR_SECS: f32 = 0.16f32;
    const PAUSE_OFF_FREQ_HZ: f32 = 523.25f32;
    const PAUSE_OFF_STEP_SEMI: f32 = 5.0f32;
    const PAUSE_OFF_DUR_SECS: f32 = 0.10f32;
    const UNMUTE_FREQ_HZ: f32 = 880.0f32;
    const UNMUTE_DUR_SECS: f32 = 0.035f32;
    const UI_GAIN: f32 = 0.75f32;
    const UI_PRIO: u8 = 250;

    // TopOut クラッシュ
    const TOPOUT_START_CUT_HZ: f32 = 2_200.0f32;
    const TOPOUT_END_CUT_HZ: f32 = 180.0f32;
    const TOPOUT_DUR_SECS: f32 = 0.36f32;
    const TOPOUT_GAIN: f32 = 0.85f32;
    const TOPOUT_PRIO: u8 = 245;
}

/// 事前登録済みファミコン風 8-bit 効果音パッチ群。
pub struct SfxBank {
    move_patch: PatchId,
    rotate_patch: PatchId,
    tspin_ready_patch: PatchId,
    soft_drop_patch: PatchId,
    hard_sweep_patch: PatchId,
    hard_impact_patch: PatchId,
    land_patch: PatchId,
    lock_tone_patch: PatchId,
    lock_noise_patch: PatchId,
    hold_ok_patch: PatchId,
    hold_ng_patch: PatchId,
    clear_single_patch: PatchId,
    clear_double_patch: PatchId,
    clear_triple_patch: PatchId,
    clear_quad_patch: PatchId,
    clear_quad_noise_patch: PatchId,
    tspin_clear_patch: PatchId,
    tspin_noise_patch: PatchId,
    combo_patch: PatchId,
    b2b_patch: PatchId,
    perfect_clear_patch: PatchId,
    level_up_patch: PatchId,
    danger_patch: PatchId,
    pause_on_patch: PatchId,
    pause_off_patch: PatchId,
    unmute_blip_patch: PatchId,
    topout_crash_patch: PatchId,
}

impl SfxBank {
    /// ミキサ初期化時に全 SE パッチを事前登録する。
    pub fn register_all(mixer: &mut AudioMixer) -> Result<Self, AudioError> {
        Ok(Self {
            move_patch: mixer.register_patch(raw_pulse_blip(
                SfxSpec::DUTY_25,
                SfxSpec::MOVE_FREQ_HZ,
                SfxSpec::MOVE_DUR_SECS,
                SfxSpec::FULL_GAIN,
            ))?,
            rotate_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_25,
                SfxSpec::ROT_FREQ_HZ,
                SfxSpec::ROT_STEP_SEMI,
                SfxSpec::ROT_STEP_AT_SECS,
                SfxSpec::ROT_DUR_SECS,
            ))?,
            tspin_ready_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_12_5,
                SfxSpec::TSPIN_READY_FREQ_HZ,
                SfxSpec::TSPIN_READY_STEP_SEMI,
                SfxSpec::TSPIN_READY_STEP_AT_SECS,
                SfxSpec::TSPIN_READY_DUR_SECS,
            ))?,
            soft_drop_patch: mixer.register_patch(raw_triangle_step(
                SfxSpec::SOFT_DROP_FREQ_HZ,
                SfxSpec::SOFT_DROP_STEP_SEMI,
                SfxSpec::SOFT_DROP_STEP_AT_SECS,
                SfxSpec::SOFT_DROP_DUR_SECS,
            ))?,
            hard_sweep_patch: mixer.register_patch(raw_pulse_sweep(
                SfxSpec::DUTY_25,
                SfxSpec::HARD_SWEEP_START_HZ,
                SfxSpec::HARD_SWEEP_END_SEMI,
                SfxSpec::HARD_SWEEP_DUR_SECS,
            ))?,
            hard_impact_patch: mixer.register_patch(SfxPatchBuilder::impact(
                SfxSpec::HARD_IMPACT_PUNCH_HZ,
                SfxSpec::HARD_IMPACT_CUTOFF_HZ,
                SfxSpec::HARD_IMPACT_DUR_SECS,
            ))?,
            land_patch: mixer.register_patch(raw_triangle_tap(
                SfxSpec::LAND_FREQ_HZ,
                SfxSpec::LAND_DUR_SECS,
            ))?,
            lock_tone_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_25,
                SfxSpec::LOCK_TONE_FREQ_HZ,
                SfxSpec::LOCK_TONE_STEP_SEMI,
                SfxSpec::LOCK_TONE_STEP_AT_SECS,
                SfxSpec::LOCK_DUR_SECS,
            ))?,
            lock_noise_patch: mixer.register_patch(SfxPatchBuilder::noise_burst(
                false,
                BiquadMode::LowPass,
                SfxSpec::LOCK_NOISE_START_CUT_HZ,
                SfxSpec::LOCK_NOISE_END_CUT_HZ,
                SfxSpec::LOCK_DUR_SECS,
            ))?,
            hold_ok_patch: mixer.register_patch(raw_pulse_sweep(
                SfxSpec::DUTY_50,
                SfxSpec::HOLD_OK_FREQ_HZ,
                SfxSpec::HOLD_OK_SWEEP_SEMI,
                SfxSpec::HOLD_OK_DUR_SECS,
            ))?,
            hold_ng_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_12_5,
                SfxSpec::HOLD_NG_FREQ_HZ,
                SfxSpec::HOLD_NG_STEP_SEMI,
                SfxSpec::HOLD_NG_STEP_AT_SECS,
                SfxSpec::HOLD_NG_DUR_SECS,
            ))?,
            clear_single_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_25,
                SfxSpec::SINGLE_FREQ_HZ,
                SfxSpec::SINGLE_STEP_SEMI,
                SfxSpec::SINGLE_DUR_SECS * 0.40f32,
                SfxSpec::SINGLE_DUR_SECS,
            ))?,
            clear_double_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_25,
                SfxSpec::DOUBLE_FREQ_HZ,
                SfxSpec::DOUBLE_STEP_SEMI,
                SfxSpec::DOUBLE_DUR_SECS * 0.40f32,
                SfxSpec::DOUBLE_DUR_SECS,
            ))?,
            clear_triple_patch: mixer.register_patch(raw_pulse_sweep_and_step(
                SfxSpec::DUTY_25,
                SfxSpec::TRIPLE_FREQ_HZ,
                SfxSpec::TRIPLE_SWEEP_SEMI,
                SfxSpec::TRIPLE_STEP_SEMI,
                SfxSpec::TRIPLE_DUR_SECS,
            ))?,
            clear_quad_patch: mixer.register_patch(
                raw_pulse_sweep_and_step(
                    SfxSpec::DUTY_12_5,
                    SfxSpec::QUAD_FREQ_HZ,
                    SfxSpec::QUAD_SWEEP_SEMI,
                    SfxSpec::QUAD_STEP_SEMI,
                    SfxSpec::QUAD_DUR_SECS,
                )
                .with_vibrato(SfxSpec::QUAD_VIB_RATE_HZ, SfxSpec::QUAD_VIB_DEPTH_SEMI),
            )?,
            clear_quad_noise_patch: mixer.register_patch(
                SfxPatchBuilder::noise_burst(
                    false,
                    BiquadMode::BandPass,
                    SfxSpec::QUAD_NOISE_START_CUT_HZ,
                    SfxSpec::QUAD_NOISE_END_CUT_HZ,
                    SfxSpec::QUAD_NOISE_DUR_SECS,
                )
                .with_filter_sweep(FilterSweepConfig::new().with_sweep(
                    0.0f32,
                    -16.0f32,
                    SfxSpec::QUAD_NOISE_DUR_SECS * 0.85f32,
                )),
            )?,
            tspin_clear_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_12_5,
                SfxSpec::TSPIN_CLEAR_FREQ_HZ,
                SfxSpec::TSPIN_CLEAR_STEP_SEMI,
                SfxSpec::TSPIN_CLEAR_DUR_SECS * 0.35f32,
                SfxSpec::TSPIN_CLEAR_DUR_SECS,
            ))?,
            tspin_noise_patch: mixer.register_patch(SfxPatchBuilder::noise_burst(
                false,
                BiquadMode::BandPass,
                SfxSpec::TSPIN_NOISE_START_CUT_HZ,
                SfxSpec::TSPIN_NOISE_END_CUT_HZ,
                SfxSpec::TSPIN_NOISE_DUR_SECS,
            ))?,
            combo_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_50,
                SfxSpec::COMBO_FREQ_HZ,
                SfxSpec::COMBO_STEP_SEMI,
                SfxSpec::COMBO_DUR_SECS * 0.35f32,
                SfxSpec::COMBO_DUR_SECS,
            ))?,
            b2b_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_12_5,
                SfxSpec::B2B_FREQ_HZ,
                SfxSpec::B2B_STEP_SEMI,
                SfxSpec::B2B_DUR_SECS * 0.35f32,
                SfxSpec::B2B_DUR_SECS,
            ))?,
            perfect_clear_patch: mixer.register_patch(
                raw_pulse_sweep_and_step(
                    SfxSpec::DUTY_12_5,
                    SfxSpec::PC_FREQ_HZ,
                    SfxSpec::PC_SWEEP_SEMI,
                    SfxSpec::PC_STEP_SEMI,
                    SfxSpec::PC_DUR_SECS,
                )
                .with_vibrato(SfxSpec::PC_VIB_RATE_HZ, SfxSpec::PC_VIB_DEPTH_SEMI),
            )?,
            level_up_patch: mixer.register_patch(raw_pulse_sweep(
                SfxSpec::DUTY_25,
                SfxSpec::LEVEL_UP_FREQ_HZ,
                SfxSpec::LEVEL_UP_SWEEP_SEMI,
                SfxSpec::LEVEL_UP_DUR_SECS,
            ))?,
            danger_patch: mixer.register_patch(SfxPatchBuilder::alert(
                SfxSpec::DANGER_FREQ_HZ,
                SfxSpec::DANGER_MOD_HZ,
                SfxSpec::DANGER_DUR_SECS,
            ))?,
            pause_on_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_25,
                SfxSpec::PAUSE_ON_FREQ_HZ,
                SfxSpec::PAUSE_ON_STEP_SEMI,
                SfxSpec::PAUSE_ON_DUR_SECS * 0.45f32,
                SfxSpec::PAUSE_ON_DUR_SECS,
            ))?,
            pause_off_patch: mixer.register_patch(raw_pulse_step(
                SfxSpec::DUTY_25,
                SfxSpec::PAUSE_OFF_FREQ_HZ,
                SfxSpec::PAUSE_OFF_STEP_SEMI,
                SfxSpec::PAUSE_OFF_DUR_SECS * 0.45f32,
                SfxSpec::PAUSE_OFF_DUR_SECS,
            ))?,
            unmute_blip_patch: mixer.register_patch(raw_pulse_blip(
                SfxSpec::DUTY_25,
                SfxSpec::UNMUTE_FREQ_HZ,
                SfxSpec::UNMUTE_DUR_SECS,
                SfxSpec::FULL_GAIN,
            ))?,
            topout_crash_patch: mixer.register_patch(SfxPatchBuilder::noise_burst(
                true,
                BiquadMode::LowPass,
                SfxSpec::TOPOUT_START_CUT_HZ,
                SfxSpec::TOPOUT_END_CUT_HZ,
                SfxSpec::TOPOUT_DUR_SECS,
            ))?,
        })
    }

    pub fn play_move(&self, mixer: &mut AudioMixer, col: ColIndex, width: BoardWidth) {
        let pan = calc_column_pan(col, width);
        let params = sfx_params(SfxSpec::MOVE_GAIN, SfxSpec::MOVE_PRIO).with_pan(pan);
        let _ = mixer.play_patch(self.move_patch, params);
    }

    pub fn play_rotate(&self, mixer: &mut AudioMixer, wall_kick: bool, t_spin_ready: bool) {
        let pitch = if wall_kick {
            SfxSpec::ROT_KICK_PITCH_SCALE
        } else {
            1.0f32
        };
        let params = sfx_params(SfxSpec::ROT_GAIN, SfxSpec::ROT_PRIO).with_pitch_scale(pitch);
        let _ = mixer.play_patch(self.rotate_patch, params);
        if t_spin_ready {
            let ready_params = sfx_params(SfxSpec::TSPIN_READY_GAIN, SfxSpec::TSPIN_READY_PRIO)
                .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
            let _ = mixer.play_patch(self.tspin_ready_patch, ready_params);
        }
    }

    pub fn play_soft_drop(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxSpec::SOFT_DROP_GAIN, SfxSpec::SOFT_DROP_PRIO);
        let _ = mixer.play_patch(self.soft_drop_patch, params);
    }

    pub fn play_hard_drop(&self, mixer: &mut AudioMixer, distance: DropDistance) {
        let raw_gain =
            SfxSpec::HARD_GAIN_MIN + (distance.get() as f32) * SfxSpec::HARD_GAIN_DIST_SCALE;
        let gain = if raw_gain > SfxSpec::HARD_GAIN_MAX {
            SfxSpec::HARD_GAIN_MAX
        } else {
            raw_gain
        };
        let params = sfx_params(gain, SfxSpec::HARD_PRIO);
        let _ = mixer.play_patch(self.hard_sweep_patch, params);
        let _ = mixer.play_patch(self.hard_impact_patch, params);
    }

    pub fn play_landed(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxSpec::LAND_GAIN, SfxSpec::LAND_PRIO);
        let _ = mixer.play_patch(self.land_patch, params);
    }

    pub fn play_locked(&self, mixer: &mut AudioMixer) {
        let tone_params = sfx_params(SfxSpec::LOCK_GAIN, SfxSpec::LOCK_PRIO);
        let noise_params = sfx_params(SfxSpec::LOCK_NOISE_GAIN, SfxSpec::LOCK_PRIO);
        let _ = mixer.play_patch(self.lock_tone_patch, tone_params);
        let _ = mixer.play_patch(self.lock_noise_patch, noise_params);
    }

    pub fn play_hold_swap(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxSpec::HOLD_OK_GAIN, SfxSpec::HOLD_PRIO);
        let _ = mixer.play_patch(self.hold_ok_patch, params);
    }

    pub fn play_hold_rejected(&self, mixer: &mut AudioMixer) {
        let params = sfx_params(SfxSpec::HOLD_NG_GAIN, SfxSpec::HOLD_PRIO);
        let _ = mixer.play_patch(self.hold_ng_patch, params);
    }

    pub fn play_line_clear(
        &self,
        mixer: &mut AudioMixer,
        kind: ClearKind,
        b2b: BackToBackState,
        combo: ComboState,
        perfect_clear: bool,
    ) {
        match kind {
            ClearKind::Single => {
                let p = sfx_params(SfxSpec::SINGLE_GAIN, SfxSpec::CLEAR_PRIO);
                let _ = mixer.play_patch(self.clear_single_patch, p);
            }
            ClearKind::Double => {
                let p = sfx_params(SfxSpec::DOUBLE_GAIN, SfxSpec::CLEAR_PRIO)
                    .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
                let _ = mixer.play_patch(self.clear_double_patch, p);
            }
            ClearKind::Triple => {
                let p = sfx_params(SfxSpec::TRIPLE_GAIN, SfxSpec::CLEAR_PRIO)
                    .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
                let _ = mixer.play_patch(self.clear_triple_patch, p);
            }
            ClearKind::Quad => {
                let p = sfx_params(SfxSpec::QUAD_GAIN, SfxSpec::QUAD_PRIO)
                    .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
                let pn = sfx_params(SfxSpec::QUAD_NOISE_GAIN, SfxSpec::QUAD_PRIO)
                    .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
                let _ = mixer.play_patch(self.clear_quad_patch, p);
                let _ = mixer.play_patch(self.clear_quad_noise_patch, pn);
            }
            ClearKind::TSpinZero
            | ClearKind::TSpinSingle
            | ClearKind::TSpinDouble
            | ClearKind::TSpinTriple => {
                let pitch = match kind {
                    ClearKind::TSpinZero => SfxSpec::TSPIN_SCALE_ZERO,
                    ClearKind::TSpinSingle => SfxSpec::TSPIN_SCALE_SINGLE,
                    ClearKind::TSpinDouble => SfxSpec::TSPIN_SCALE_DOUBLE,
                    _ => SfxSpec::TSPIN_SCALE_TRIPLE,
                };
                let p = sfx_params(SfxSpec::TSPIN_CLEAR_GAIN, SfxSpec::TSPIN_CLEAR_PRIO)
                    .with_pitch_scale(pitch)
                    .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
                let pn = sfx_params(SfxSpec::TSPIN_NOISE_GAIN, SfxSpec::TSPIN_CLEAR_PRIO)
                    .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
                let _ = mixer.play_patch(self.tspin_clear_patch, p);
                let _ = mixer.play_patch(self.tspin_noise_patch, pn);
            }
        }

        if let ComboState::Chain(chain) = combo
            && chain >= 1
        {
            let semis = chain.min(SfxSpec::COMBO_MAX_SEMITONES) as f32;
            let pitch = semitones_to_freq_ratio(semis);
            let p = sfx_params(SfxSpec::COMBO_GAIN, SfxSpec::COMBO_PRIO).with_pitch_scale(pitch);
            let _ = mixer.play_patch(self.combo_patch, p);
        }

        if b2b == BackToBackState::Active && matches!(kind.is_difficult(), DifficultClear::Yes) {
            let p = sfx_params(SfxSpec::B2B_GAIN, SfxSpec::B2B_PRIO);
            let _ = mixer.play_patch(self.b2b_patch, p);
        }

        if perfect_clear {
            let p = sfx_params(SfxSpec::PC_GAIN, SfxSpec::PC_PRIO)
                .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
            let _ = mixer.play_patch(self.perfect_clear_patch, p);
        }
    }

    pub fn play_level_up(&self, mixer: &mut AudioMixer) {
        let p = sfx_params(SfxSpec::LEVEL_UP_GAIN, SfxSpec::LEVEL_UP_PRIO)
            .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
        let _ = mixer.play_patch(self.level_up_patch, p);
    }

    pub fn play_danger_alert(&self, mixer: &mut AudioMixer) {
        let p = sfx_params(SfxSpec::DANGER_GAIN, SfxSpec::DANGER_PRIO)
            .with_chiptune_duck(ChiptuneChannelMask::PULSE2);
        let _ = mixer.play_patch(self.danger_patch, p);
    }

    pub fn play_pause_toggle(&self, mixer: &mut AudioMixer, paused: bool) {
        let patch = if paused {
            self.pause_on_patch
        } else {
            self.pause_off_patch
        };
        let p = ui_params(SfxSpec::UI_GAIN, SfxSpec::UI_PRIO);
        let _ = mixer.play_patch(patch, p);
    }

    pub fn play_unmute_blip(&self, mixer: &mut AudioMixer) {
        let p = ui_params(SfxSpec::UI_GAIN, SfxSpec::UI_PRIO);
        let _ = mixer.play_patch(self.unmute_blip_patch, p);
    }

    pub fn play_topout_crash(&self, mixer: &mut AudioMixer) {
        let p = sfx_params(SfxSpec::TOPOUT_GAIN, SfxSpec::TOPOUT_PRIO);
        let _ = mixer.play_patch(self.topout_crash_patch, p);
    }
}

fn calc_column_pan(col: ColIndex, width: BoardWidth) -> f32 {
    let span = width.get().saturating_sub(1);
    if span == 0 {
        return SfxSpec::CENTER_PAN;
    }
    let ratio = (col.get() as f32) / (span as f32);
    -SfxSpec::MOVE_PAN_LIMIT + ratio * SfxSpec::MOVE_PAN_SPAN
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

fn oneshot_env(duration_secs: f32, attack_secs: f32, sustain: f32) -> AdsrConfig {
    let decay = duration_secs * 0.35f32;
    let release = duration_secs * 0.30f32;
    let used = attack_secs + decay + release;
    let hold = if duration_secs > used {
        duration_secs - used
    } else {
        SfxSpec::ZERO_SECS
    };
    AdsrConfig::new()
        .with_attack_secs(attack_secs)
        .with_decay_secs(decay)
        .with_sustain_level(sustain)
        .with_release_secs(release)
        .with_sustain_hold_secs(Some(hold))
        .with_curve(EnvelopeCurve::Exponential)
}

fn raw_pulse_blip(duty: f32, freq_hz: f32, duration_secs: f32, gain: f32) -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(duty)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(freq_hz)
        .with_gain(gain)
        .with_adsr(oneshot_env(
            duration_secs,
            SfxSpec::ATTACK_SHORT,
            SfxSpec::SUSTAIN_ZERO,
        ))
}

fn raw_pulse_step(
    duty: f32,
    freq_hz: f32,
    step_semitones: f32,
    step_at_secs: f32,
    duration_secs: f32,
) -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(duty)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(freq_hz)
        .with_gain(SfxSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            duration_secs,
            SfxSpec::ATTACK_SHORT,
            SfxSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new().with_step(Some(step_at_secs), step_semitones),
        )
}

fn raw_pulse_sweep(duty: f32, freq_hz: f32, end_semitones: f32, duration_secs: f32) -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(duty)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(freq_hz)
        .with_gain(SfxSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            duration_secs,
            SfxSpec::ATTACK_SHORT,
            SfxSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(0.0f32)
                .with_end_semitones(end_semitones)
                .with_sweep_secs(duration_secs * 0.85f32),
        )
}

fn raw_pulse_sweep_and_step(
    duty: f32,
    freq_hz: f32,
    end_semitones: f32,
    step_semitones: f32,
    duration_secs: f32,
) -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(duty)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(freq_hz)
        .with_gain(SfxSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            duration_secs,
            SfxSpec::ATTACK_MED,
            SfxSpec::SUSTAIN_HIGH,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(0.0f32)
                .with_end_semitones(end_semitones)
                .with_sweep_secs(duration_secs * 0.82f32)
                .with_step(Some(duration_secs * 0.35f32), step_semitones),
        )
        .with_filter(BiquadMode::LowPass, 9_600.0f32, SfxSpec::FILTER_Q_BRIGHT)
}

fn raw_triangle_step(
    freq_hz: f32,
    step_semitones: f32,
    step_at_secs: f32,
    duration_secs: f32,
) -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Triangle)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(freq_hz)
        .with_gain(SfxSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            duration_secs,
            SfxSpec::ATTACK_SHORT,
            SfxSpec::SUSTAIN_LOW,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new().with_step(Some(step_at_secs), step_semitones),
        )
}

fn raw_triangle_tap(freq_hz: f32, duration_secs: f32) -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Triangle)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(freq_hz)
        .with_gain(SfxSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            duration_secs,
            SfxSpec::ATTACK_SHORT,
            SfxSpec::SUSTAIN_ZERO,
        ))
        .with_filter(BiquadMode::LowPass, 1_400.0f32, SfxSpec::FILTER_Q_NOISE)
}
