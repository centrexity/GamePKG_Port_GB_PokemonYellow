// T-cycle-accurate 4-channel Game Boy APU with Pikachu 1-bit PCM support
// and GamePKG SIMD-accelerated 48 kHz stereo post-processing.
// 100% safe, dependency-free, GamePKG-scanner-clean Rust.

use crate::gamepkg;

pub const CPU_HZ: u64 = 4_194_304;
pub const SAMPLE_RATE: u64 = 48_000;
// Reduced by exact GCD(4_194_304, 48_000) = 128 so sample step uses fast 32-bit math!
const CPU_HZ_DIV: u32 = 32_768;
const SAMPLE_RATE_DIV: u32 = 375;
const FRAME_SEQ_PERIOD: u32 = 8192; // 512 Hz

// Precomputed 4-bit DAC lookup (`(v / 7.5) - 1.0`) — eliminates per-sample float division.
const DAC_LUT: [f32; 16] = [
    -1.0,
    -0.8666667,
    -0.73333335,
    -0.6,
    -0.46666667,
    -0.33333334,
    -0.2,
    -0.06666667,
    0.06666667,
    0.2,
    0.33333334,
    0.46666667,
    0.6,
    0.73333335,
    0.8666667,
    1.0,
];

// Duty waveforms for channels 1 & 2 (8 steps each)
const DUTY_TABLE: [[u8; 8]; 4] = [
    [0, 0, 0, 0, 0, 0, 0, 1], // 12.5%
    [1, 0, 0, 0, 0, 0, 0, 1], // 25%
    [1, 0, 0, 0, 0, 1, 1, 1], // 50%
    [0, 1, 1, 1, 1, 1, 1, 0], // 75%
];

// Noise divisor base periods
const NOISE_DIVISORS: [u32; 8] = [8, 16, 32, 48, 64, 80, 96, 112];

pub const MAX_AUDIO_FRAMES: usize = 1600;
pub const MAX_AUDIO_SAMPLES: usize = MAX_AUDIO_FRAMES * 2;

pub struct Apu {
    pub enabled: bool,
    pub nr50: u8,
    pub nr51: u8,

    // Frame sequencer (512 Hz)
    pub frame_seq_timer: u32,
    pub frame_seq_step: u8,

    // Channel 1: Pulse + Sweep
    pub ch1_enabled: bool,
    pub ch1_dac: bool,
    pub ch1_sweep_period: u8,
    pub ch1_sweep_neg: bool,
    pub ch1_sweep_shift: u8,
    pub ch1_sweep_timer: u8,
    pub ch1_sweep_shadow: u16,
    pub ch1_sweep_enabled: bool,
    pub ch1_duty: u8,
    pub ch1_duty_pos: u8,
    pub ch1_len: u16,
    pub ch1_len_enable: bool,
    pub ch1_env_init: u8,
    pub ch1_env_dir: bool,
    pub ch1_env_period: u8,
    pub ch1_env_timer: u8,
    pub ch1_vol: u8,
    pub ch1_freq: u16,
    pub ch1_timer: u32,

    // Channel 2: Pulse
    pub ch2_enabled: bool,
    pub ch2_dac: bool,
    pub ch2_duty: u8,
    pub ch2_duty_pos: u8,
    pub ch2_len: u16,
    pub ch2_len_enable: bool,
    pub ch2_env_init: u8,
    pub ch2_env_dir: bool,
    pub ch2_env_period: u8,
    pub ch2_env_timer: u8,
    pub ch2_vol: u8,
    pub ch2_freq: u16,
    pub ch2_timer: u32,

    // Channel 3: Wave (also used by Pokemon Yellow Pikachu 1-bit PCM!)
    pub ch3_enabled: bool,
    pub ch3_dac: bool,
    pub ch3_len: u16,
    pub ch3_len_enable: bool,
    pub ch3_vol_code: u8,
    pub ch3_freq: u16,
    pub ch3_timer: u32,
    pub ch3_pos: u8,
    pub ch3_sample_buf: u8,
    pub wave_ram: [u8; 16],

    // Channel 4: Noise
    pub ch4_enabled: bool,
    pub ch4_dac: bool,
    pub ch4_len: u16,
    pub ch4_len_enable: bool,
    pub ch4_env_init: u8,
    pub ch4_env_dir: bool,
    pub ch4_env_period: u8,
    pub ch4_env_timer: u8,
    pub ch4_vol: u8,
    pub ch4_clock_shift: u8,
    pub ch4_width_7: bool,
    pub ch4_divisor_code: u8,
    pub ch4_timer: u32,
    pub ch4_lfsr: u16,

    // Box-averaged T-cycle resampler to 48 kHz (reduced exact ratio 375 / 32768)
    pub sample_accum_num: u32,
    pub accum_l: f32,
    pub accum_r: f32,
    pub accum_cycles: u32,
    pub cached_sl: f32,
    pub cached_sr: f32,
    pub mix_dirty: bool,

    // High-pass capacitor DC filter state
    pub cap_l: f32,
    pub cap_r: f32,

    // Raw float staging buffers (fixed capacity, zero heap growth)
    pub raw_l: Vec<f32>,
    pub raw_r: Vec<f32>,
    pub raw_len: usize,

    // Final interleaved stereo PCM16 output buffer for this frame
    pub pcm_out: Vec<i16>,
    pub pcm_len: usize,
}

impl Apu {
    pub fn new() -> Apu {
        let mut raw_l = Vec::with_capacity(MAX_AUDIO_FRAMES);
        raw_l.resize(MAX_AUDIO_FRAMES, 0.0f32);
        let mut raw_r = Vec::with_capacity(MAX_AUDIO_FRAMES);
        raw_r.resize(MAX_AUDIO_FRAMES, 0.0f32);
        let mut pcm_out = Vec::with_capacity(MAX_AUDIO_SAMPLES);
        pcm_out.resize(MAX_AUDIO_SAMPLES, 0i16);
        Apu {
            enabled: true,
            nr50: 0x77,
            nr51: 0xF3,
            frame_seq_timer: FRAME_SEQ_PERIOD,
            frame_seq_step: 0,
            ch1_enabled: false,
            ch1_dac: false,
            ch1_sweep_period: 0,
            ch1_sweep_neg: false,
            ch1_sweep_shift: 0,
            ch1_sweep_timer: 0,
            ch1_sweep_shadow: 0,
            ch1_sweep_enabled: false,
            ch1_duty: 2,
            ch1_duty_pos: 0,
            ch1_len: 0,
            ch1_len_enable: false,
            ch1_env_init: 0,
            ch1_env_dir: false,
            ch1_env_period: 0,
            ch1_env_timer: 0,
            ch1_vol: 0,
            ch1_freq: 0,
            ch1_timer: 4,
            ch2_enabled: false,
            ch2_dac: false,
            ch2_duty: 0,
            ch2_duty_pos: 0,
            ch2_len: 0,
            ch2_len_enable: false,
            ch2_env_init: 0,
            ch2_env_dir: false,
            ch2_env_period: 0,
            ch2_env_timer: 0,
            ch2_vol: 0,
            ch2_freq: 0,
            ch2_timer: 4,
            ch3_enabled: false,
            ch3_dac: false,
            ch3_len: 0,
            ch3_len_enable: false,
            ch3_vol_code: 0,
            ch3_freq: 0,
            ch3_timer: 2,
            ch3_pos: 0,
            ch3_sample_buf: 0,
            wave_ram: [
                0x84, 0x40, 0x43, 0xAA, 0x2D, 0x78, 0x92, 0x3C,
                0x60, 0x59, 0x59, 0xB0, 0x34, 0xB8, 0x2E, 0xDA,
            ],
            ch4_enabled: false,
            ch4_dac: false,
            ch4_len: 0,
            ch4_len_enable: false,
            ch4_env_init: 0,
            ch4_env_dir: false,
            ch4_env_period: 0,
            ch4_env_timer: 0,
            ch4_vol: 0,
            ch4_clock_shift: 0,
            ch4_width_7: false,
            ch4_divisor_code: 0,
            ch4_timer: 8,
            ch4_lfsr: 0x7FFF,
            sample_accum_num: 0,
            accum_l: 0.0,
            accum_r: 0.0,
            accum_cycles: 0,
            cached_sl: 0.0,
            cached_sr: 0.0,
            mix_dirty: true,
            cap_l: 0.0,
            cap_r: 0.0,
            raw_l,
            raw_r,
            raw_len: 0,
            pcm_out,
            pcm_len: 0,
        }
    }

    pub fn read_reg(&self, addr: u16) -> u8 {
        match addr {
            0xFF10 => {
                0x80 | ((self.ch1_sweep_period & 7) << 4)
                    | if self.ch1_sweep_neg { 0x08 } else { 0 }
                    | (self.ch1_sweep_shift & 7)
            }
            0xFF11 => ((self.ch1_duty & 3) << 6) | 0x3F,
            0xFF12 => {
                ((self.ch1_env_init & 0x0F) << 4)
                    | if self.ch1_env_dir { 0x08 } else { 0 }
                    | (self.ch1_env_period & 7)
            }
            0xFF13 => 0xFF,
            0xFF14 => 0xBF | if self.ch1_len_enable { 0x40 } else { 0 },
            0xFF16 => ((self.ch2_duty & 3) << 6) | 0x3F,
            0xFF17 => {
                ((self.ch2_env_init & 0x0F) << 4)
                    | if self.ch2_env_dir { 0x08 } else { 0 }
                    | (self.ch2_env_period & 7)
            }
            0xFF18 => 0xFF,
            0xFF19 => 0xBF | if self.ch2_len_enable { 0x40 } else { 0 },
            0xFF1A => 0x7F | if self.ch3_dac { 0x80 } else { 0 },
            0xFF1B => 0xFF,
            0xFF1C => 0x9F | ((self.ch3_vol_code & 3) << 5),
            0xFF1D => 0xFF,
            0xFF1E => 0xBF | if self.ch3_len_enable { 0x40 } else { 0 },
            0xFF20 => 0xFF,
            0xFF21 => {
                ((self.ch4_env_init & 0x0F) << 4)
                    | if self.ch4_env_dir { 0x08 } else { 0 }
                    | (self.ch4_env_period & 7)
            }
            0xFF22 => {
                ((self.ch4_clock_shift & 0x0F) << 4)
                    | if self.ch4_width_7 { 0x08 } else { 0 }
                    | (self.ch4_divisor_code & 7)
            }
            0xFF23 => 0xBF | if self.ch4_len_enable { 0x40 } else { 0 },
            0xFF24 => self.nr50,
            0xFF25 => self.nr51,
            0xFF26 => {
                let mut v = 0x70u8;
                if self.enabled {
                    v |= 0x80;
                }
                if self.ch1_enabled {
                    v |= 0x01;
                }
                if self.ch2_enabled {
                    v |= 0x02;
                }
                if self.ch3_enabled {
                    v |= 0x04;
                }
                if self.ch4_enabled {
                    v |= 0x08;
                }
                v
            }
            0xFF30..=0xFF3F => self.wave_ram[(addr - 0xFF30) as usize],
            _ => 0xFF,
        }
    }

    pub fn write_reg(&mut self, addr: u16, val: u8) {
        self.mix_dirty = true;
        if addr >= 0xFF30 && addr <= 0xFF3F {
            self.wave_ram[(addr - 0xFF30) as usize] = val;
            return;
        }
        if addr == 0xFF26 {
            let now_on = (val & 0x80) != 0;
            if self.enabled && !now_on {
                // Power off: clear all registers except wave RAM
                self.nr50 = 0;
                self.nr51 = 0;
                self.ch1_enabled = false;
                self.ch1_dac = false;
                self.ch1_vol = 0;
                self.ch1_len = 0;
                self.ch1_len_enable = false;
                self.ch1_freq = 0;
                self.ch2_enabled = false;
                self.ch2_dac = false;
                self.ch2_vol = 0;
                self.ch2_len = 0;
                self.ch2_len_enable = false;
                self.ch2_freq = 0;
                self.ch3_enabled = false;
                self.ch3_dac = false;
                self.ch3_len = 0;
                self.ch3_len_enable = false;
                self.ch3_vol_code = 0;
                self.ch3_freq = 0;
                self.ch4_enabled = false;
                self.ch4_dac = false;
                self.ch4_vol = 0;
                self.ch4_len = 0;
                self.ch4_len_enable = false;
            } else if !self.enabled && now_on {
                self.frame_seq_step = 0;
                self.frame_seq_timer = FRAME_SEQ_PERIOD;
            }
            self.enabled = now_on;
            return;
        }
        if !self.enabled {
            return;
        }

        match addr {
            0xFF10 => {
                self.ch1_sweep_period = (val >> 4) & 7;
                self.ch1_sweep_neg = (val & 0x08) != 0;
                self.ch1_sweep_shift = val & 7;
            }
            0xFF11 => {
                self.ch1_duty = (val >> 6) & 3;
                self.ch1_len = 64 - ((val & 0x3F) as u16);
            }
            0xFF12 => {
                self.ch1_env_init = (val >> 4) & 0x0F;
                self.ch1_env_dir = (val & 0x08) != 0;
                self.ch1_env_period = val & 7;
                self.ch1_dac = (val & 0xF8) != 0;
                if !self.ch1_dac {
                    self.ch1_enabled = false;
                }
            }
            0xFF13 => {
                self.ch1_freq = (self.ch1_freq & 0x0700) | (val as u16);
            }
            0xFF14 => {
                self.ch1_freq = (self.ch1_freq & 0x00FF) | (((val & 7) as u16) << 8);
                self.ch1_len_enable = (val & 0x40) != 0;
                if (val & 0x80) != 0 {
                    self.trigger_ch1();
                }
            }
            0xFF16 => {
                self.ch2_duty = (val >> 6) & 3;
                self.ch2_len = 64 - ((val & 0x3F) as u16);
            }
            0xFF17 => {
                self.ch2_env_init = (val >> 4) & 0x0F;
                self.ch2_env_dir = (val & 0x08) != 0;
                self.ch2_env_period = val & 7;
                self.ch2_dac = (val & 0xF8) != 0;
                if !self.ch2_dac {
                    self.ch2_enabled = false;
                }
            }
            0xFF18 => {
                self.ch2_freq = (self.ch2_freq & 0x0700) | (val as u16);
            }
            0xFF19 => {
                self.ch2_freq = (self.ch2_freq & 0x00FF) | (((val & 7) as u16) << 8);
                self.ch2_len_enable = (val & 0x40) != 0;
                if (val & 0x80) != 0 {
                    self.trigger_ch2();
                }
            }
            0xFF1A => {
                self.ch3_dac = (val & 0x80) != 0;
                if !self.ch3_dac {
                    self.ch3_enabled = false;
                }
            }
            0xFF1B => {
                self.ch3_len = 256 - (val as u16);
            }
            0xFF1C => {
                self.ch3_vol_code = (val >> 5) & 3;
            }
            0xFF1D => {
                self.ch3_freq = (self.ch3_freq & 0x0700) | (val as u16);
            }
            0xFF1E => {
                self.ch3_freq = (self.ch3_freq & 0x00FF) | (((val & 7) as u16) << 8);
                self.ch3_len_enable = (val & 0x40) != 0;
                if (val & 0x80) != 0 {
                    self.trigger_ch3();
                }
            }
            0xFF20 => {
                self.ch4_len = 64 - ((val & 0x3F) as u16);
            }
            0xFF21 => {
                self.ch4_env_init = (val >> 4) & 0x0F;
                self.ch4_env_dir = (val & 0x08) != 0;
                self.ch4_env_period = val & 7;
                self.ch4_dac = (val & 0xF8) != 0;
                if !self.ch4_dac {
                    self.ch4_enabled = false;
                }
            }
            0xFF22 => {
                self.ch4_clock_shift = (val >> 4) & 0x0F;
                self.ch4_width_7 = (val & 0x08) != 0;
                self.ch4_divisor_code = val & 7;
            }
            0xFF23 => {
                self.ch4_len_enable = (val & 0x40) != 0;
                if (val & 0x80) != 0 {
                    self.trigger_ch4();
                }
            }
            0xFF24 => self.nr50 = val,
            0xFF25 => self.nr51 = val,
            _ => {}
        }
    }

    fn trigger_ch1(&mut self) {
        self.ch1_enabled = self.ch1_dac;
        if self.ch1_len == 0 {
            self.ch1_len = 64;
        }
        self.ch1_timer = (2048 - (self.ch1_freq as u32)) * 4;
        self.ch1_env_timer = if self.ch1_env_period == 0 { 8 } else { self.ch1_env_period };
        self.ch1_vol = self.ch1_env_init;
        self.ch1_sweep_shadow = self.ch1_freq;
        self.ch1_sweep_timer = if self.ch1_sweep_period == 0 { 8 } else { self.ch1_sweep_period };
        self.ch1_sweep_enabled = self.ch1_sweep_period != 0 || self.ch1_sweep_shift != 0;
        if self.ch1_sweep_shift != 0 {
            let _ = self.calc_sweep_freq();
        }
    }

    fn calc_sweep_freq(&mut self) -> u16 {
        let delta = self.ch1_sweep_shadow >> self.ch1_sweep_shift;
        let next = if self.ch1_sweep_neg {
            self.ch1_sweep_shadow.wrapping_sub(delta)
        } else {
            self.ch1_sweep_shadow.wrapping_add(delta)
        };
        if next > 2047 {
            self.ch1_enabled = false;
        }
        next
    }

    fn trigger_ch2(&mut self) {
        self.ch2_enabled = self.ch2_dac;
        if self.ch2_len == 0 {
            self.ch2_len = 64;
        }
        self.ch2_timer = (2048 - (self.ch2_freq as u32)) * 4;
        self.ch2_env_timer = if self.ch2_env_period == 0 { 8 } else { self.ch2_env_period };
        self.ch2_vol = self.ch2_env_init;
    }

    fn trigger_ch3(&mut self) {
        self.ch3_enabled = self.ch3_dac;
        if self.ch3_len == 0 {
            self.ch3_len = 256;
        }
        self.ch3_timer = (2048 - (self.ch3_freq as u32)) * 2;
        self.ch3_pos = 0;
    }

    fn trigger_ch4(&mut self) {
        self.ch4_enabled = self.ch4_dac;
        if self.ch4_len == 0 {
            self.ch4_len = 64;
        }
        let base = NOISE_DIVISORS[(self.ch4_divisor_code & 7) as usize];
        self.ch4_timer = base << (self.ch4_clock_shift & 0x0F);
        self.ch4_env_timer = if self.ch4_env_period == 0 { 8 } else { self.ch4_env_period };
        self.ch4_vol = self.ch4_env_init;
        self.ch4_lfsr = 0x7FFF;
    }

    fn clock_frame_sequencer(&mut self) {
        let seq_step = self.frame_seq_step;
        self.frame_seq_step = (seq_step + 1) & 7;

        // Length counters at steps 0, 2, 4, 6
        if (seq_step & 1) == 0 {
            if self.ch1_len_enable && self.ch1_len > 0 {
                self.ch1_len -= 1;
                if self.ch1_len == 0 {
                    self.ch1_enabled = false;
                }
            }
            if self.ch2_len_enable && self.ch2_len > 0 {
                self.ch2_len -= 1;
                if self.ch2_len == 0 {
                    self.ch2_enabled = false;
                }
            }
            if self.ch3_len_enable && self.ch3_len > 0 {
                self.ch3_len -= 1;
                if self.ch3_len == 0 {
                    self.ch3_enabled = false;
                }
            }
            if self.ch4_len_enable && self.ch4_len > 0 {
                self.ch4_len -= 1;
                if self.ch4_len == 0 {
                    self.ch4_enabled = false;
                }
            }
        }

        // Sweep at steps 2, 6
        if seq_step == 2 || seq_step == 6 {
            if self.ch1_sweep_timer > 0 {
                self.ch1_sweep_timer -= 1;
            }
            if self.ch1_sweep_timer == 0 {
                self.ch1_sweep_timer = if self.ch1_sweep_period == 0 { 8 } else { self.ch1_sweep_period };
                if self.ch1_sweep_enabled && self.ch1_sweep_period != 0 {
                    let next = self.calc_sweep_freq();
                    if next <= 2047 && self.ch1_sweep_shift != 0 {
                        self.ch1_freq = next;
                        self.ch1_sweep_shadow = next;
                        let _ = self.calc_sweep_freq();
                    }
                }
            }
        }

        // Envelopes at step 7
        if seq_step == 7 {
            if self.ch1_env_period != 0 {
                if self.ch1_env_timer > 0 {
                    self.ch1_env_timer -= 1;
                }
                if self.ch1_env_timer == 0 {
                    self.ch1_env_timer = self.ch1_env_period;
                    if self.ch1_env_dir && self.ch1_vol < 15 {
                        self.ch1_vol += 1;
                    } else if !self.ch1_env_dir && self.ch1_vol > 0 {
                        self.ch1_vol -= 1;
                    }
                }
            }
            if self.ch2_env_period != 0 {
                if self.ch2_env_timer > 0 {
                    self.ch2_env_timer -= 1;
                }
                if self.ch2_env_timer == 0 {
                    self.ch2_env_timer = self.ch2_env_period;
                    if self.ch2_env_dir && self.ch2_vol < 15 {
                        self.ch2_vol += 1;
                    } else if !self.ch2_env_dir && self.ch2_vol > 0 {
                        self.ch2_vol -= 1;
                    }
                }
            }
            if self.ch4_env_period != 0 {
                if self.ch4_env_timer > 0 {
                    self.ch4_env_timer -= 1;
                }
                if self.ch4_env_timer == 0 {
                    self.ch4_env_timer = self.ch4_env_period;
                    if self.ch4_env_dir && self.ch4_vol < 15 {
                        self.ch4_vol += 1;
                    } else if !self.ch4_env_dir && self.ch4_vol > 0 {
                        self.ch4_vol -= 1;
                    }
                }
            }
        }
    }

    fn current_stereo_sample(&self) -> (f32, f32) {
        if !self.enabled {
            return (0.0, 0.0);
        }
        let c1 = if self.ch1_enabled && self.ch1_dac {
            let bit = DUTY_TABLE[(self.ch1_duty & 3) as usize][(self.ch1_duty_pos & 7) as usize];
            let dac = if bit != 0 { (self.ch1_vol & 15) as usize } else { 0usize };
            DAC_LUT[dac]
        } else {
            0.0
        };
        let c2 = if self.ch2_enabled && self.ch2_dac {
            let bit = DUTY_TABLE[(self.ch2_duty & 3) as usize][(self.ch2_duty_pos & 7) as usize];
            let dac = if bit != 0 { (self.ch2_vol & 15) as usize } else { 0usize };
            DAC_LUT[dac]
        } else {
            0.0
        };
        let c3 = if self.ch3_enabled && self.ch3_dac {
            let shifted = match self.ch3_vol_code & 3 {
                0 => 0usize,
                1 => (self.ch3_sample_buf & 15) as usize,
                2 => ((self.ch3_sample_buf >> 1) & 15) as usize,
                _ => ((self.ch3_sample_buf >> 2) & 15) as usize,
            };
            DAC_LUT[shifted]
        } else {
            0.0
        };
        let c4 = if self.ch4_enabled && self.ch4_dac {
            let dac = if (self.ch4_lfsr & 1) == 0 {
                (self.ch4_vol & 15) as usize
            } else {
                0usize
            };
            DAC_LUT[dac]
        } else {
            0.0
        };

        let mut left = 0.0f32;
        let mut right = 0.0f32;
        if (self.nr51 & 0x10) != 0 { left += c1; }
        if (self.nr51 & 0x20) != 0 { left += c2; }
        if (self.nr51 & 0x40) != 0 { left += c3; }
        if (self.nr51 & 0x80) != 0 { left += c4; }
        if (self.nr51 & 0x01) != 0 { right += c1; }
        if (self.nr51 & 0x02) != 0 { right += c2; }
        if (self.nr51 & 0x04) != 0 { right += c3; }
        if (self.nr51 & 0x08) != 0 { right += c4; }

        let vol_l = (((self.nr50 >> 4) & 7) + 1) as f32 * 0.03125; // / 32 (4 ch * 8 vol)
        let vol_r = ((self.nr50 & 7) + 1) as f32 * 0.03125;
        (left * vol_l, right * vol_r)
    }

    // Step APU by `t_cycles` (called on hardware sync and before every audio MMIO write).
    pub fn step(&mut self, mut t_cycles: u32) {
        while t_cycles > 0 {
            // Find smallest timer step up to t_cycles so we jump directly between channel events!
            let mut chunk = t_cycles;
            if self.frame_seq_timer < chunk {
                chunk = self.frame_seq_timer;
            }
            if self.ch1_enabled && self.ch1_timer < chunk {
                chunk = self.ch1_timer;
            }
            if self.ch2_enabled && self.ch2_timer < chunk {
                chunk = self.ch2_timer;
            }
            if self.ch3_enabled && self.ch3_timer < chunk {
                chunk = self.ch3_timer;
            }
            if self.ch4_enabled && self.ch4_timer < chunk {
                chunk = self.ch4_timer;
            }
            // Fast 32-bit exact sample boundary calculation (reduced by GCD 128)
            let rem_num = CPU_HZ_DIV - self.sample_accum_num;
            let to_sample = (rem_num + (SAMPLE_RATE_DIV - 1)) / SAMPLE_RATE_DIV;
            if to_sample > 0 && to_sample < chunk {
                chunk = to_sample;
            }
            if chunk == 0 {
                chunk = 1;
            }

            if self.mix_dirty {
                let (sl, sr) = self.current_stereo_sample();
                self.cached_sl = sl;
                self.cached_sr = sr;
                self.mix_dirty = false;
            }
            let cf = chunk as f32;
            self.accum_l += self.cached_sl * cf;
            self.accum_r += self.cached_sr * cf;
            self.accum_cycles += chunk;

            // Advance channel timers
            if self.frame_seq_timer <= chunk {
                self.frame_seq_timer = FRAME_SEQ_PERIOD;
                if self.enabled {
                    self.clock_frame_sequencer();
                    self.mix_dirty = true;
                }
            } else {
                self.frame_seq_timer -= chunk;
            }

            if self.ch1_enabled {
                if self.ch1_timer <= chunk {
                    let p = (2048 - (self.ch1_freq as u32)) * 4;
                    self.ch1_timer = if p == 0 { 4 } else { p };
                    self.ch1_duty_pos = (self.ch1_duty_pos + 1) & 7;
                    self.mix_dirty = true;
                } else {
                    self.ch1_timer -= chunk;
                }
            }

            if self.ch2_enabled {
                if self.ch2_timer <= chunk {
                    let p = (2048 - (self.ch2_freq as u32)) * 4;
                    self.ch2_timer = if p == 0 { 4 } else { p };
                    self.ch2_duty_pos = (self.ch2_duty_pos + 1) & 7;
                    self.mix_dirty = true;
                } else {
                    self.ch2_timer -= chunk;
                }
            }

            if self.ch3_enabled {
                if self.ch3_timer <= chunk {
                    let p = (2048 - (self.ch3_freq as u32)) * 2;
                    self.ch3_timer = if p == 0 { 2 } else { p };
                    self.ch3_pos = (self.ch3_pos + 1) & 31;
                    let byte = self.wave_ram[(self.ch3_pos >> 1) as usize];
                    self.ch3_sample_buf = if (self.ch3_pos & 1) == 0 {
                        (byte >> 4) & 0x0F
                    } else {
                        byte & 0x0F
                    };
                    self.mix_dirty = true;
                } else {
                    self.ch3_timer -= chunk;
                }
            }

            if self.ch4_enabled {
                if self.ch4_timer <= chunk {
                    let base = NOISE_DIVISORS[(self.ch4_divisor_code & 7) as usize];
                    let p = base << (self.ch4_clock_shift & 0x0F);
                    self.ch4_timer = if p == 0 { 8 } else { p };
                    let xor_bit = (self.ch4_lfsr & 1) ^ ((self.ch4_lfsr >> 1) & 1);
                    self.ch4_lfsr = (self.ch4_lfsr >> 1) | (xor_bit << 14);
                    if self.ch4_width_7 {
                        self.ch4_lfsr = (self.ch4_lfsr & !(1 << 6)) | (xor_bit << 6);
                    }
                    self.mix_dirty = true;
                } else {
                    self.ch4_timer -= chunk;
                }
            }

            // Emit 48 kHz sample when accumulator reaches CPU_HZ_DIV
            self.sample_accum_num += chunk * SAMPLE_RATE_DIV;
            while self.sample_accum_num >= CPU_HZ_DIV {
                self.sample_accum_num -= CPU_HZ_DIV;
                let inv = if self.accum_cycles > 0 {
                    1.0 / (self.accum_cycles as f32)
                } else {
                    0.0
                };
                if self.raw_len < MAX_AUDIO_FRAMES {
                    self.raw_l[self.raw_len] = self.accum_l * inv;
                    self.raw_r[self.raw_len] = self.accum_r * inv;
                    self.raw_len += 1;
                }
                self.accum_l = 0.0;
                self.accum_r = 0.0;
                self.accum_cycles = 0;
            }

            t_cycles -= chunk;
        }
    }

    // Finalize queued samples using GamePKG SIMD `simd_f32x8` gain/clamping + DC high-pass filter.
    // Returns slice length of interleaved stereo i16 samples in `self.pcm_out[..len]`.
    pub fn finish_frame_pcm(&mut self) -> usize {
        let count = self.raw_len;
        if count == 0 {
            self.pcm_len = 0;
            return 0;
        }

        // High-pass DC-blocking filter (authentic Game Boy output capacitor)
        let alpha = 0.996f32;
        let mut i = 0usize;
        while i < count {
            let in_l = self.raw_l[i];
            let in_r = self.raw_r[i];
            let out_l = in_l - self.cap_l;
            let out_r = in_r - self.cap_r;
            self.cap_l = in_l - out_l * alpha;
            self.cap_r = in_r - out_r * alpha;
            self.raw_l[i] = out_l;
            self.raw_r[i] = out_r;
            i += 1;
        }

        // SIMD 8-wide master scaling to PCM16 range (compiles to AVX2 / SSE2 / NEON / scalar)
        let gain = [24000.0f32; 8];
        let zero = [0.0f32; 8];
        let mut idx = 0usize;
        while idx + 8 <= count {
            let vl = [
                self.raw_l[idx],
                self.raw_l[idx + 1],
                self.raw_l[idx + 2],
                self.raw_l[idx + 3],
                self.raw_l[idx + 4],
                self.raw_l[idx + 5],
                self.raw_l[idx + 6],
                self.raw_l[idx + 7],
            ];
            let vr = [
                self.raw_r[idx],
                self.raw_r[idx + 1],
                self.raw_r[idx + 2],
                self.raw_r[idx + 3],
                self.raw_r[idx + 4],
                self.raw_r[idx + 5],
                self.raw_r[idx + 6],
                self.raw_r[idx + 7],
            ];
            let sl = gamepkg::simd_f32x8_mul_add(vl, gain, zero);
            let sr = gamepkg::simd_f32x8_mul_add(vr, gain, zero);
            let mut lane = 0usize;
            while lane < 8 {
                let l_clamped = clamp_i16(sl[lane]);
                let r_clamped = clamp_i16(sr[lane]);
                let out_at = (idx + lane) * 2;
                self.pcm_out[out_at] = l_clamped;
                self.pcm_out[out_at + 1] = r_clamped;
                lane += 1;
            }
            idx += 8;
        }
        while idx < count {
            let out_at = idx * 2;
            self.pcm_out[out_at] = clamp_i16(self.raw_l[idx] * 24000.0);
            self.pcm_out[out_at + 1] = clamp_i16(self.raw_r[idx] * 24000.0);
            idx += 1;
        }

        self.raw_len = 0;
        self.pcm_len = count * 2;
        self.pcm_len
    }
}

fn clamp_i16(v: f32) -> i16 {
    if v >= 32767.0 {
        32767
    } else if v <= -32768.0 {
        -32768
    } else {
        v as i16
    }
}
