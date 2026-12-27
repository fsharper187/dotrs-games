use dotrs_audio::{
    AdsrConfig, BiquadMode, EnvelopeCurve, FilterSweepConfig, LfoConfig, LfoWaveform,
    ModulationConfig, PitchEnvelopeConfig, SynthPatch, SynthWaveform, WaveformQuality,
};

/// 全 19 種固有 8-bit 効果音パッチの合成パラメータ定数群。
pub struct PatchSpec;

impl PatchSpec {
    // 共通エンベロープ比率・既定値
    const ZERO_SECS: f32 = 0.0f32;
    const ATTACK_CRISP: f32 = 0.002f32;
    const ATTACK_FAST: f32 = 0.003f32;
    const ATTACK_SOFT: f32 = 0.005f32;
    const DECAY_RATIO: f32 = 0.34f32;
    const RELEASE_RATIO: f32 = 0.28f32;
    const SWEEP_RATIO: f32 = 0.84f32;
    const STEP_AT_EARLY: f32 = 0.36f32;
    const STEP_AT_MID: f32 = 0.44f32;
    const SUSTAIN_ZERO: f32 = 0.0f32;
    const SUSTAIN_LOW: f32 = 0.28f32;
    const SUSTAIN_MID: f32 = 0.52f32;
    const SUSTAIN_HIGH: f32 = 0.72f32;
    const FULL_GAIN: f32 = 1.0f32;
    const UNIT_SEMI: f32 = 0.0f32;

    // パルスデューティ比
    const DUTY_NARROW: f32 = 0.125f32;
    const DUTY_QUARTER: f32 = 0.25f32;
    const DUTY_SQUARE: f32 = 0.50f32;

    // フィルタ Q 値
    const FILTER_Q_WARM: f32 = 0.9f32;
    const FILTER_Q_TIGHT: f32 = 1.4f32;
    const FILTER_Q_RESO: f32 = 2.2f32;
    const FILTER_Q_ZAP: f32 = 2.8f32;

    // 1〜4: 4 方向ターン（互いに波形・周波数・動きが異なる）
    const TURN_UP_HZ: f32 = 587.33f32;
    const TURN_UP_STEP_SEMI: f32 = 3.0f32;
    const TURN_UP_DUR_SECS: f32 = 0.042f32;

    const TURN_DOWN_HZ: f32 = 392.00f32;
    const TURN_DOWN_SWEEP_SEMI: f32 = -4.0f32;
    const TURN_DOWN_DUR_SECS: f32 = 0.046f32;

    const TURN_LEFT_HZ: f32 = 440.00f32;
    const TURN_LEFT_STEP_SEMI: f32 = -1.5f32;
    const TURN_LEFT_HPF_HZ: f32 = 220.0f32;
    const TURN_LEFT_DUR_SECS: f32 = 0.036f32;

    const TURN_RIGHT_HZ: f32 = 523.25f32;
    const TURN_RIGHT_STEP_SEMI: f32 = 2.0f32;
    const TURN_RIGHT_DUR_SECS: f32 = 0.044f32;

    // 5: 外周ワープポータル
    const WRAP_HZ: f32 = 260.0f32;
    const WRAP_SWEEP_SEMI: f32 = 19.0f32;
    const WRAP_VIB_RATE_HZ: f32 = 22.0f32;
    const WRAP_VIB_DEPTH_SEMI: f32 = 0.65f32;
    const WRAP_BPF_HZ: f32 = 640.0f32;
    const WRAP_FLT_END_SEMI: f32 = 22.0f32;
    const WRAP_DUR_SECS: f32 = 0.21f32;

    // 6〜7: リンゴ捕食（噛みつきノイズ＋2 音上昇チャイム）
    const CRUNCH_REF_HZ: f32 = 440.0f32;
    const CRUNCH_BPF_START_HZ: f32 = 2_800.0f32;
    const CRUNCH_FLT_END_SEMI: f32 = -14.0f32;
    const CRUNCH_DUR_SECS: f32 = 0.034f32;
    const CRUNCH_SEED: u64 = 0x5A4E_A11E_0006_0001;

    const CHIME_HZ: f32 = 587.33f32;
    const CHIME_STEP_SEMI: f32 = 7.0f32;
    const CHIME_DUR_SECS: f32 = 0.145f32;

    // 8〜9: スピードアップ / 最高速度到達
    const SPEEDUP_HZ: f32 = 659.25f32;
    const SPEEDUP_SWEEP_SEMI: f32 = 12.0f32;
    const SPEEDUP_STEP_SEMI: f32 = 5.0f32;
    const SPEEDUP_DUR_SECS: f32 = 0.24f32;

    const MAX_SPEED_HZ: f32 = 783.99f32;
    const MAX_SPEED_SWEEP_SEMI: f32 = 12.0f32;
    const MAX_SPEED_STEP_SEMI: f32 = 12.0f32;
    const MAX_SPEED_VIB_RATE_HZ: f32 = 20.0f32;
    const MAX_SPEED_VIB_DEPTH_SEMI: f32 = 0.55f32;
    const MAX_SPEED_LPF_HZ: f32 = 8_800.0f32;
    const MAX_SPEED_DUR_SECS: f32 = 0.42f32;

    // 10〜11: 壁激突（重低音インパクト＋爆発クラッシュ）
    const WALL_THUD_HZ: f32 = 130.0f32;
    const WALL_THUD_END_SEMI: f32 = -22.2f32;
    const WALL_THUD_LPF_HZ: f32 = 480.0f32;
    const WALL_THUD_DUR_SECS: f32 = 0.19f32;

    const WALL_BURST_REF_HZ: f32 = 440.0f32;
    const WALL_BURST_LPF_HZ: f32 = 2_200.0f32;
    const WALL_BURST_END_SEMI: f32 = -46.5f32;
    const WALL_BURST_DUR_SECS: f32 = 0.34f32;
    const WALL_BURST_SEED: u64 = 0x5A4E_C1A5_0011_0002;

    // 12: 自己衝突専用（電撃・めまいザップ）
    const SELF_ZAP_HZ: f32 = 780.0f32;
    const SELF_ZAP_END_SEMI: f32 = -32.4f32;
    const SELF_ZAP_VIB_RATE_HZ: f32 = 28.0f32;
    const SELF_ZAP_VIB_DEPTH_SEMI: f32 = 1.4f32;
    const SELF_ZAP_TREM_RATE_HZ: f32 = 24.0f32;
    const SELF_ZAP_TREM_DEPTH: f32 = 0.55f32;
    const SELF_ZAP_BPF_HZ: f32 = 1_450.0f32;
    const SELF_ZAP_FLT_END_SEMI: f32 = -24.0f32;
    const SELF_ZAP_DUR_SECS: f32 = 0.38f32;

    // 13: 盤面完全制覇スパークル
    const VICTORY_HZ: f32 = 1_046.50f32;
    const VICTORY_SWEEP_SEMI: f32 = 12.0f32;
    const VICTORY_STEP_SEMI: f32 = 7.0f32;
    const VICTORY_VIB_RATE_HZ: f32 = 16.0f32;
    const VICTORY_VIB_DEPTH_SEMI: f32 = 0.30f32;
    const VICTORY_DUR_SECS: f32 = 0.46f32;

    // 14〜19: UI 操作音 6 種（それぞれ個別登録）
    const PAUSE_ON_HZ: f32 = 783.99f32;
    const PAUSE_ON_STEP_SEMI: f32 = -5.0f32;
    const PAUSE_ON_DUR_SECS: f32 = 0.14f32;

    const PAUSE_OFF_HZ: f32 = 587.33f32;
    const PAUSE_OFF_STEP_SEMI: f32 = 5.0f32;
    const PAUSE_OFF_DUR_SECS: f32 = 0.12f32;

    const UNMUTE_HZ: f32 = 1_318.51f32;
    const UNMUTE_DUR_SECS: f32 = 0.095f32;

    const VOL_STEP_HZ: f32 = 330.0f32;
    const VOL_STEP_LPF_HZ: f32 = 1_800.0f32;
    const VOL_STEP_DUR_SECS: f32 = 0.048f32;

    const VOL_LIMIT_HZ: f32 = 146.83f32;
    const VOL_LIMIT_STEP_SEMI: f32 = -3.0f32;
    const VOL_LIMIT_LPF_HZ: f32 = 520.0f32;
    const VOL_LIMIT_DUR_SECS: f32 = 0.072f32;

    const RESTART_HZ: f32 = 523.25f32;
    const RESTART_SWEEP_SEMI: f32 = 7.0f32;
    const RESTART_STEP_SEMI: f32 = 5.0f32;
    const RESTART_DUR_SECS: f32 = 0.22f32;
}

fn oneshot_env(duration_secs: f32, attack_secs: f32, sustain: f32) -> AdsrConfig {
    let decay = duration_secs * PatchSpec::DECAY_RATIO;
    let release = duration_secs * PatchSpec::RELEASE_RATIO;
    let used = attack_secs + decay + release;
    let hold = if duration_secs > used {
        duration_secs - used
    } else {
        PatchSpec::ZERO_SECS
    };
    AdsrConfig::new()
        .with_attack_secs(attack_secs)
        .with_decay_secs(decay)
        .with_sustain_level(sustain)
        .with_release_secs(release)
        .with_sustain_hold_secs(Some(hold))
        .with_curve(EnvelopeCurve::Exponential)
}

/// 1. `TurnUp`：軽快な高め 25% 矩形波の上向きショートブリップ。
pub fn build_turn_up_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_QUARTER)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::TURN_UP_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::TURN_UP_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_ZERO,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::TURN_UP_DUR_SECS * PatchSpec::STEP_AT_EARLY),
            PatchSpec::TURN_UP_STEP_SEMI,
        ))
}

/// 2. `TurnDown`：温かみのある低め 50% 矩形波の下向きショートスイープ。
pub fn build_turn_down_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_SQUARE)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::TURN_DOWN_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::TURN_DOWN_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_LOW,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::TURN_DOWN_SWEEP_SEMI)
                .with_sweep_secs(PatchSpec::TURN_DOWN_DUR_SECS * PatchSpec::SWEEP_RATIO),
        )
}

/// 3. `TurnLeft`：歯切れ良い 12.5% ナローパルスのハイパスクリック。
pub fn build_turn_left_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_NARROW)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::TURN_LEFT_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::TURN_LEFT_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_ZERO,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::TURN_LEFT_DUR_SECS * PatchSpec::STEP_AT_MID),
            PatchSpec::TURN_LEFT_STEP_SEMI,
        ))
        .with_filter(
            BiquadMode::HighPass,
            PatchSpec::TURN_LEFT_HPF_HZ,
            PatchSpec::FILTER_Q_WARM,
        )
}

/// 4. `TurnRight`：明るい中高域 `RawSteps` 三角波の短ステップ音。
pub fn build_turn_right_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Triangle)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::TURN_RIGHT_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::TURN_RIGHT_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_LOW,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::TURN_RIGHT_DUR_SECS * PatchSpec::STEP_AT_EARLY),
            PatchSpec::TURN_RIGHT_STEP_SEMI,
        ))
}

/// 5. `WrapPortal`：上昇ノコギリ波＋ビブラート＋バンドパススイープの SF ワープ音。
pub fn build_wrap_portal_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Saw)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::WRAP_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::WRAP_DUR_SECS,
            PatchSpec::ATTACK_FAST,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::WRAP_SWEEP_SEMI)
                .with_sweep_secs(PatchSpec::WRAP_DUR_SECS * PatchSpec::SWEEP_RATIO),
        )
        .with_vibrato(PatchSpec::WRAP_VIB_RATE_HZ, PatchSpec::WRAP_VIB_DEPTH_SEMI)
        .with_filter(
            BiquadMode::BandPass,
            PatchSpec::WRAP_BPF_HZ,
            PatchSpec::FILTER_Q_RESO,
        )
        .with_filter_sweep(FilterSweepConfig::new().with_sweep(
            PatchSpec::UNIT_SEMI,
            PatchSpec::WRAP_FLT_END_SEMI,
            PatchSpec::WRAP_DUR_SECS * PatchSpec::SWEEP_RATIO,
        ))
}

/// 6. `EatAppleCrunch`：リンゴを齧る極短ホワイトノイズ噛みつきアタック。
pub fn build_eat_apple_crunch_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::WhiteNoise)
        .with_base_freq_hz(PatchSpec::CRUNCH_REF_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_noise_seed(PatchSpec::CRUNCH_SEED)
        .with_adsr(oneshot_env(
            PatchSpec::CRUNCH_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_ZERO,
        ))
        .with_filter(
            BiquadMode::BandPass,
            PatchSpec::CRUNCH_BPF_START_HZ,
            PatchSpec::FILTER_Q_TIGHT,
        )
        .with_filter_sweep(FilterSweepConfig::new().with_sweep(
            PatchSpec::UNIT_SEMI,
            PatchSpec::CRUNCH_FLT_END_SEMI,
            PatchSpec::CRUNCH_DUR_SECS * PatchSpec::SWEEP_RATIO,
        ))
}

/// 7. `EatAppleChime`：丸みのある 50% 矩形波による完全 5 度 2 音上昇チャイム。
pub fn build_eat_apple_chime_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_SQUARE)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::CHIME_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::CHIME_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::CHIME_DUR_SECS * PatchSpec::STEP_AT_EARLY),
            PatchSpec::CHIME_STEP_SEMI,
        ))
}

/// 8. `SpeedUp`：12.5% ナローパルスの高速上昇パワーアップ音。
pub fn build_speed_up_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_NARROW)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::SPEEDUP_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::SPEEDUP_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::SPEEDUP_SWEEP_SEMI)
                .with_sweep_secs(PatchSpec::SPEEDUP_DUR_SECS * PatchSpec::SWEEP_RATIO)
                .with_step(
                    Some(PatchSpec::SPEEDUP_DUR_SECS * PatchSpec::STEP_AT_EARLY),
                    PatchSpec::SPEEDUP_STEP_SEMI,
                ),
        )
}

/// 9. `MaxSpeedReached`：最高速度 Lv10 到達専用のオクターブ跳躍＋ビブラート輝き音。
pub fn build_max_speed_reached_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_QUARTER)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::MAX_SPEED_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::MAX_SPEED_DUR_SECS,
            PatchSpec::ATTACK_FAST,
            PatchSpec::SUSTAIN_HIGH,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::MAX_SPEED_SWEEP_SEMI)
                .with_sweep_secs(PatchSpec::MAX_SPEED_DUR_SECS * PatchSpec::SWEEP_RATIO)
                .with_step(
                    Some(PatchSpec::MAX_SPEED_DUR_SECS * PatchSpec::STEP_AT_MID),
                    PatchSpec::MAX_SPEED_STEP_SEMI,
                ),
        )
        .with_vibrato(
            PatchSpec::MAX_SPEED_VIB_RATE_HZ,
            PatchSpec::MAX_SPEED_VIB_DEPTH_SEMI,
        )
        .with_filter(
            BiquadMode::LowPass,
            PatchSpec::MAX_SPEED_LPF_HZ,
            PatchSpec::FILTER_Q_TIGHT,
        )
}

/// 10. `WallCrashThud`：壁激突レイヤ 1 の重低音三角波インパクト。
pub fn build_wall_crash_thud_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Triangle)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::WALL_THUD_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::WALL_THUD_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_LOW,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::WALL_THUD_END_SEMI)
                .with_sweep_secs(PatchSpec::WALL_THUD_DUR_SECS * PatchSpec::SWEEP_RATIO),
        )
        .with_filter(
            BiquadMode::LowPass,
            PatchSpec::WALL_THUD_LPF_HZ,
            PatchSpec::FILTER_Q_TIGHT,
        )
}

/// 11. `WallCrashBurst`：壁激突レイヤ 2 のローパス減衰ピンクノイズ爆発音。
pub fn build_wall_crash_burst_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::PinkNoise)
        .with_base_freq_hz(PatchSpec::WALL_BURST_REF_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_noise_seed(PatchSpec::WALL_BURST_SEED)
        .with_adsr(oneshot_env(
            PatchSpec::WALL_BURST_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_LOW,
        ))
        .with_filter(
            BiquadMode::LowPass,
            PatchSpec::WALL_BURST_LPF_HZ,
            PatchSpec::FILTER_Q_WARM,
        )
        .with_filter_sweep(FilterSweepConfig::new().with_sweep(
            PatchSpec::UNIT_SEMI,
            PatchSpec::WALL_BURST_END_SEMI,
            PatchSpec::WALL_BURST_DUR_SECS * PatchSpec::SWEEP_RATIO,
        ))
}

/// 12. `SelfBiteZap`：自己衝突専用の電撃・めまいビブラート＆トレモロ下降音。
pub fn build_self_bite_zap_patch() -> SynthPatch {
    let mod_cfg = ModulationConfig::new()
        .with_vibrato(
            LfoConfig::new()
                .with_waveform(LfoWaveform::Sine)
                .with_rate_hz(PatchSpec::SELF_ZAP_VIB_RATE_HZ),
            PatchSpec::SELF_ZAP_VIB_DEPTH_SEMI,
        )
        .with_tremolo(
            LfoConfig::new()
                .with_waveform(LfoWaveform::Square)
                .with_rate_hz(PatchSpec::SELF_ZAP_TREM_RATE_HZ),
            PatchSpec::SELF_ZAP_TREM_DEPTH,
        );
    SynthPatch::new()
        .with_waveform(SynthWaveform::Saw)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::SELF_ZAP_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::SELF_ZAP_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::SELF_ZAP_END_SEMI)
                .with_sweep_secs(PatchSpec::SELF_ZAP_DUR_SECS * PatchSpec::SWEEP_RATIO),
        )
        .with_modulation(mod_cfg)
        .with_filter(
            BiquadMode::BandPass,
            PatchSpec::SELF_ZAP_BPF_HZ,
            PatchSpec::FILTER_Q_ZAP,
        )
        .with_filter_sweep(FilterSweepConfig::new().with_sweep(
            PatchSpec::UNIT_SEMI,
            PatchSpec::SELF_ZAP_FLT_END_SEMI,
            PatchSpec::SELF_ZAP_DUR_SECS * PatchSpec::SWEEP_RATIO,
        ))
}

/// 13. `VictorySparkle`：全マス制覇ファンファーレ冒頭の高域正弦波スパークル音。
pub fn build_victory_sparkle_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Sine)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::VICTORY_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::VICTORY_DUR_SECS,
            PatchSpec::ATTACK_SOFT,
            PatchSpec::SUSTAIN_HIGH,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::VICTORY_SWEEP_SEMI)
                .with_sweep_secs(PatchSpec::VICTORY_DUR_SECS * PatchSpec::SWEEP_RATIO)
                .with_step(
                    Some(PatchSpec::VICTORY_DUR_SECS * PatchSpec::STEP_AT_EARLY),
                    PatchSpec::VICTORY_STEP_SEMI,
                ),
        )
        .with_vibrato(
            PatchSpec::VICTORY_VIB_RATE_HZ,
            PatchSpec::VICTORY_VIB_DEPTH_SEMI,
        )
}

/// 14. `UiPauseOn`：一時停止時の落ち着いた 2 音下降コードトーン。
pub fn build_ui_pause_on_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_SQUARE)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::PAUSE_ON_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::PAUSE_ON_DUR_SECS,
            PatchSpec::ATTACK_FAST,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::PAUSE_ON_DUR_SECS * PatchSpec::STEP_AT_MID),
            PatchSpec::PAUSE_ON_STEP_SEMI,
        ))
}

/// 15. `UiPauseOff`：再開時の明るい 2 音上昇コードトーン。
pub fn build_ui_pause_off_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_SQUARE)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::PAUSE_OFF_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::PAUSE_OFF_DUR_SECS,
            PatchSpec::ATTACK_FAST,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::PAUSE_OFF_DUR_SECS * PatchSpec::STEP_AT_MID),
            PatchSpec::PAUSE_OFF_STEP_SEMI,
        ))
}

/// 16. `UiUnmute`：ミュート解除を伝える澄んだ高域正弦波ベル音。
pub fn build_ui_unmute_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Sine)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::UNMUTE_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::UNMUTE_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_LOW,
        ))
}

/// 17. `UiVolumeStep`：現在音量に比例してピッチ変化する柔らかい三角波ゲージ音。
pub fn build_ui_volume_step_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Triangle)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::VOL_STEP_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::VOL_STEP_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_LOW,
        ))
        .with_filter(
            BiquadMode::LowPass,
            PatchSpec::VOL_STEP_LPF_HZ,
            PatchSpec::FILTER_Q_WARM,
        )
}

/// 18. `UiVolumeLimit`：音量上下限到達を知らせる控えめな低音バウンド音。
pub fn build_ui_volume_limit_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::Triangle)
        .with_quality(WaveformQuality::RawSteps)
        .with_base_freq_hz(PatchSpec::VOL_LIMIT_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::VOL_LIMIT_DUR_SECS,
            PatchSpec::ATTACK_CRISP,
            PatchSpec::SUSTAIN_ZERO,
        ))
        .with_pitch_envelope(PitchEnvelopeConfig::new().with_step(
            Some(PatchSpec::VOL_LIMIT_DUR_SECS * PatchSpec::STEP_AT_EARLY),
            PatchSpec::VOL_LIMIT_STEP_SEMI,
        ))
        .with_filter(
            BiquadMode::LowPass,
            PatchSpec::VOL_LIMIT_LPF_HZ,
            PatchSpec::FILTER_Q_WARM,
        )
}

/// 19. `UiRestart`：リスタート時の爽快なアーケードスタート上昇チャイム音。
pub fn build_ui_restart_patch() -> SynthPatch {
    SynthPatch::new()
        .with_waveform(SynthWaveform::VariablePulse)
        .with_pulse_duty(PatchSpec::DUTY_QUARTER)
        .with_quality(WaveformQuality::PolyBlep)
        .with_base_freq_hz(PatchSpec::RESTART_HZ)
        .with_gain(PatchSpec::FULL_GAIN)
        .with_adsr(oneshot_env(
            PatchSpec::RESTART_DUR_SECS,
            PatchSpec::ATTACK_FAST,
            PatchSpec::SUSTAIN_MID,
        ))
        .with_pitch_envelope(
            PitchEnvelopeConfig::new()
                .with_start_semitones(PatchSpec::UNIT_SEMI)
                .with_end_semitones(PatchSpec::RESTART_SWEEP_SEMI)
                .with_sweep_secs(PatchSpec::RESTART_DUR_SECS * PatchSpec::SWEEP_RATIO)
                .with_step(
                    Some(PatchSpec::RESTART_DUR_SECS * PatchSpec::STEP_AT_MID),
                    PatchSpec::RESTART_STEP_SEMI,
                ),
        )
}
