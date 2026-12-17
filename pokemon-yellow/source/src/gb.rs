// Game Boy / Game Boy Color hardware runtime for statically recompiled Pokemon Yellow.
// Contains CPU register state, ALU/CB helpers, MBC5 mapper, WRAM/HRAM/SRAM,
// Timer, Joypad, Serial, OAM DMA, and Interrupt controller.
//
// Zero SM83 instruction fetching or opcode decoding happens here: execution
// dispatches directly to statically compiled Rust functions in `crate::recomp`.

pub const SRAM_BYTES: usize = 32768; // 4 x 8 KiB MBC5 SRAM banks
pub const WRAM_BYTES: usize = 32768; // 8 x 4 KiB CGB WRAM banks (DMG uses 0..1)
pub const FRAME_CYCLES: u32 = 70224; // Exact Game Boy frame period in T-cycles

// Joypad button bit masks (1 = pressed)
pub const BTN_A: u8 = 0x01;
pub const BTN_B: u8 = 0x02;
pub const BTN_SELECT: u8 = 0x04;
pub const BTN_START: u8 = 0x08;
pub const BTN_RIGHT: u8 = 0x10;
pub const BTN_LEFT: u8 = 0x20;
pub const BTN_UP: u8 = 0x40;
pub const BTN_DOWN: u8 = 0x80;

// Flag bits in F register
const FLAG_Z: u8 = 0x80;
const FLAG_N: u8 = 0x40;
const FLAG_H: u8 = 0x20;
const FLAG_C: u8 = 0x10;

pub struct Gb {
    // SM83 registers
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,

    // Interrupt & halt state
    pub ime: bool,
    pub ime_delay: u8,
    pub halted: bool,
    pub halt_bug: bool,
    pub ie: u8,
    pub if_reg: u8,

    // Timing (4.194304 MHz T-cycles)
    pub cycles: u64,
    pub hw_cycles: u64,
    pub next_event: u64,
    pub frame_target: u64,
    pub frame_ready: bool,

    // Cartridge (MBC5 + 1 MiB ROM + 32 KiB Battery SRAM)
    pub rom: Vec<u8>,
    pub rom_bank_lo: u8,
    pub rom_bank_hi: u8,
    pub ram_enable: bool,
    pub ram_bank: u8,
    pub sram: Vec<u8>,
    pub sram_dirty: bool,

    // Memory
    pub wram: Vec<u8>,
    pub svbk: u8,
    pub hram: [u8; 127],

    // Hardware subsystems
    pub ppu: crate::ppu::Ppu,
    pub apu: crate::apu::Apu,

    // Timer ($FF04..$FF07)
    pub div_counter: u16,
    pub tima: u8,
    pub tma: u8,
    pub tac: u8,

    // Joypad ($FF00)
    pub joyp_select: u8,
    pub buttons: u8,

    // Serial ($FF01..$FF02)
    pub sb: u8,
    pub sc: u8,
    pub serial_active: bool,
    pub serial_timer: u32,

    // CGB mode flag + CGB VRAM DMA (HDMA1..5: $FF51..$FF55)
    pub cgb_mode: bool,
    pub hdma_src_hi: u8,
    pub hdma_src_lo: u8,
    pub hdma_dst_hi: u8,
    pub hdma_dst_lo: u8,
    pub hdma_active: bool,
    pub hdma_remaining: u8,

    // Telemetry / diagnostics
    pub total_frames: u64,
    pub uncompiled_hits: u64,
    pub last_uncompiled_bank: u8,
    pub last_uncompiled_pc: u16,
}

impl Gb {
    pub fn new(rom_bytes: Vec<u8>, cgb_mode: bool) -> Gb {
        let mut sram = Vec::with_capacity(SRAM_BYTES);
        sram.resize(SRAM_BYTES, 0xFFu8);
        let mut wram = Vec::with_capacity(WRAM_BYTES);
        wram.resize(WRAM_BYTES, 0u8);

        // Post-boot-ROM register state (CGB: A=0x11; DMG: A=0x01)
        let init_a = if cgb_mode { 0x11u8 } else { 0x01u8 };
        let init_d = if cgb_mode { 0xFFu8 } else { 0x00u8 };
        let init_e = if cgb_mode { 0x56u8 } else { 0xD8u8 };
        let init_h = if cgb_mode { 0x00u8 } else { 0x01u8 };
        let init_l = if cgb_mode { 0x0Du8 } else { 0x4Du8 };

        let mut g = Gb {
            a: init_a,
            f: 0x80,
            b: 0x00,
            c: 0x00,
            d: init_d,
            e: init_e,
            h: init_h,
            l: init_l,
            sp: 0xFFFE,
            pc: 0x0100,
            ime: false,
            ime_delay: 0,
            halted: false,
            halt_bug: false,
            ie: 0,
            if_reg: 0x01,
            cycles: 0,
            hw_cycles: 0,
            next_event: 80,
            frame_target: FRAME_CYCLES as u64,
            frame_ready: false,
            rom: rom_bytes,
            rom_bank_lo: 1,
            rom_bank_hi: 0,
            ram_enable: false,
            ram_bank: 0,
            sram,
            sram_dirty: false,
            wram,
            svbk: 1,
            hram: [0u8; 127],
            ppu: crate::ppu::Ppu::new(cgb_mode),
            apu: crate::apu::Apu::new(),
            div_counter: 0xABCC,
            tima: 0,
            tma: 0,
            tac: 0,
            joyp_select: 0x30,
            buttons: 0,
            sb: 0,
            sc: 0x7E,
            serial_active: false,
            serial_timer: 0,
            cgb_mode,
            hdma_src_hi: 0,
            hdma_src_lo: 0,
            hdma_dst_hi: 0,
            hdma_dst_lo: 0,
            hdma_active: false,
            hdma_remaining: 0xFF,
            total_frames: 0,
            uncompiled_hits: 0,
            last_uncompiled_bank: 0,
            last_uncompiled_pc: 0,
        };
        g.recompute_next_event();
        g
    }

    pub fn load_sram(&mut self, data: &[u8]) {
        let len = if data.len() < SRAM_BYTES {
            data.len()
        } else {
            SRAM_BYTES
        };
        let mut i = 0usize;
        while i < len {
            self.sram[i] = data[i];
            i += 1;
        }
        self.sram_dirty = false;
    }

    pub fn set_buttons(&mut self, held: u8) {
        let newly_pressed = held & (!self.buttons);
        self.buttons = held;
        if newly_pressed != 0 {
            let select_btns = (self.joyp_select & 0x20) == 0;
            let select_dpad = (self.joyp_select & 0x10) == 0;
            if (select_btns && (newly_pressed & 0x0F) != 0)
                || (select_dpad && (newly_pressed & 0xF0) != 0)
            {
                self.if_reg |= 0x10;
            }
        }
    }

    pub fn effective_rom_bank(&self) -> u8 {
        let bank = (((self.rom_bank_hi as u16) << 8) | (self.rom_bank_lo as u16)) & 63;
        bank as u8
    }

    // 16-bit register pair getters/setters
    pub fn af(&self) -> u16 {
        ((self.a as u16) << 8) | ((self.f & 0xF0) as u16)
    }
    pub fn set_af(&mut self, v: u16) {
        self.a = (v >> 8) as u8;
        self.f = (v as u8) & 0xF0;
    }
    pub fn bc(&self) -> u16 {
        ((self.b as u16) << 8) | (self.c as u16)
    }
    pub fn set_bc(&mut self, v: u16) {
        self.b = (v >> 8) as u8;
        self.c = v as u8;
    }
    pub fn de(&self) -> u16 {
        ((self.d as u16) << 8) | (self.e as u16)
    }
    pub fn set_de(&mut self, v: u16) {
        self.d = (v >> 8) as u8;
        self.e = v as u8;
    }
    pub fn hl(&self) -> u16 {
        ((self.h as u16) << 8) | (self.l as u16)
    }
    pub fn set_hl(&mut self, v: u16) {
        self.h = (v >> 8) as u8;
        self.l = v as u8;
    }

    // Flag queries
    pub fn flag_z(&self) -> bool {
        (self.f & FLAG_Z) != 0
    }
    pub fn flag_n(&self) -> bool {
        (self.f & FLAG_N) != 0
    }
    pub fn flag_h(&self) -> bool {
        (self.f & FLAG_H) != 0
    }
    pub fn flag_c(&self) -> bool {
        (self.f & FLAG_C) != 0
    }

    pub fn pending_irq(&self) -> bool {
        self.ime && ((self.ie & self.if_reg & 0x1F) != 0)
    }

    pub fn should_yield(&self) -> bool {
        self.halted || self.frame_ready || self.pending_irq()
    }

    // Advance CPU clock by `t` T-cycles (called once per instruction fetch/execute).
    pub fn tick(&mut self, t: u32) {
        if self.ime_delay != 0 {
            self.ime_delay -= 1;
            if self.ime_delay == 0 {
                self.ime = true;
            }
        }
        self.cycles += t as u64;
        if self.cycles >= self.next_event {
            self.sync_hardware();
        }
    }

    pub fn sync_hardware(&mut self) {
        if self.cycles <= self.hw_cycles {
            return;
        }
        let delta = (self.cycles - self.hw_cycles) as u32;
        self.hw_cycles = self.cycles;

        // 1. Timer (DIV + TIMA)
        self.step_timer(delta);

        // 2. Serial
        if self.serial_active {
            if self.serial_timer <= delta {
                self.serial_active = false;
                self.serial_timer = 0;
                self.sb = 0xFF; // No link cable partner
                self.sc &= 0x7F;
                self.if_reg |= 0x08;
            } else {
                self.serial_timer -= delta;
            }
        }

        // 3. PPU
        let ppu_irqs = self.ppu.step(delta);
        self.if_reg |= ppu_irqs;
        if self.ppu.frame_complete {
            self.ppu.frame_complete = false;
            self.frame_ready = true;
        }

        // 4. APU
        self.apu.step(delta);

        // Safety frame boundary when LCD is disabled so host loop never stalls
        if self.cycles >= self.frame_target {
            self.frame_ready = true;
        }

        self.recompute_next_event();
    }

    fn recompute_next_event(&mut self) {
        let mut soonest = self.ppu.cycles_until_next_event() as u64;
        if (self.tac & 0x04) != 0 {
            let period = timer_period(self.tac);
            let mask = period - 1;
            let rem_tick = period - ((self.div_counter as u32) & mask);
            let ticks_to_ovf = (256u32 - (self.tima as u32)) as u64;
            let timer_cycles = (rem_tick as u64) + (ticks_to_ovf.saturating_sub(1)) * (period as u64);
            if timer_cycles < soonest {
                soonest = timer_cycles;
            }
        }
        if self.serial_active && (self.serial_timer as u64) < soonest {
            soonest = self.serial_timer as u64;
        }
        if self.frame_target > self.hw_cycles {
            let rem_frame = self.frame_target - self.hw_cycles;
            if rem_frame < soonest {
                soonest = rem_frame;
            }
        }
        if soonest == 0 {
            soonest = 1;
        }
        self.next_event = self.hw_cycles + soonest;
    }

    fn step_timer(&mut self, delta: u32) {
        let old_div = self.div_counter;
        self.div_counter = old_div.wrapping_add(delta as u16);
        if (self.tac & 0x04) == 0 {
            return;
        }
        let period = timer_period(self.tac);
        let phase = (old_div as u32) & (period - 1);
        let ticks = (phase + delta) / period;
        if ticks == 0 {
            return;
        }
        let mut rem = ticks;
        while rem > 0 {
            let to_ovf = 256u32 - (self.tima as u32);
            if rem >= to_ovf {
                rem -= to_ovf;
                self.tima = self.tma;
                self.if_reg |= 0x04;
            } else {
                self.tima = self.tima.wrapping_add(rem as u8);
                rem = 0;
            }
        }
    }

    // Memory bus (each access adds 4 T-cycles for exact M-cycle timing)
    pub fn read8(&mut self, addr: u16) -> u8 {
        self.cycles += 4;
        if self.cycles >= self.next_event {
            self.sync_hardware();
        }
        self.read8_raw(addr)
    }

    pub fn read8_raw(&mut self, addr: u16) -> u8 {
        if addr < 0x4000 {
            let idx = addr as usize;
            if idx < self.rom.len() {
                self.rom[idx]
            } else {
                0xFF
            }
        } else if addr < 0x8000 {
            let bank = self.effective_rom_bank() as usize;
            let idx = bank * 0x4000 + ((addr - 0x4000) as usize);
            if idx < self.rom.len() {
                self.rom[idx]
            } else {
                0xFF
            }
        } else if addr < 0xA000 {
            self.ppu.read_vram(addr)
        } else if addr < 0xC000 {
            if self.ram_enable {
                let bank = (self.ram_bank & 3) as usize;
                let idx = bank * 8192 + ((addr - 0xA000) as usize);
                self.sram[idx]
            } else {
                0xFF
            }
        } else if addr < 0xD000 {
            self.wram[(addr - 0xC000) as usize]
        } else if addr < 0xE000 {
            let bank = if self.cgb_mode {
                let b = self.svbk & 7;
                if b == 0 { 1usize } else { b as usize }
            } else {
                1usize
            };
            self.wram[bank * 4096 + ((addr - 0xD000) as usize)]
        } else if addr < 0xFE00 {
            // Echo RAM
            let echo = addr - 0x2000;
            self.read8_raw(echo)
        } else if addr < 0xFEA0 {
            self.ppu.read_oam(addr)
        } else if addr < 0xFF00 {
            0xFF
        } else if addr < 0xFF80 {
            self.sync_hardware();
            self.read_io(addr)
        } else if addr < 0xFFFF {
            self.hram[(addr - 0xFF80) as usize]
        } else {
            self.ie
        }
    }

    pub fn write8(&mut self, addr: u16, val: u8) {
        self.cycles += 4;
        if self.cycles >= self.next_event {
            self.sync_hardware();
        }
        if addr < 0x2000 {
            self.ram_enable = (val & 0x0F) == 0x0A;
        } else if addr < 0x3000 {
            self.rom_bank_lo = val;
        } else if addr < 0x4000 {
            self.rom_bank_hi = val & 1;
        } else if addr < 0x6000 {
            self.ram_bank = val & 0x0F;
        } else if addr < 0x8000 {
            // MBC5 ignores $6000..$7FFF writes
        } else if addr < 0xA000 {
            self.ppu.write_vram(addr, val);
        } else if addr < 0xC000 {
            if self.ram_enable {
                let bank = (self.ram_bank & 3) as usize;
                let idx = bank * 8192 + ((addr - 0xA000) as usize);
                if self.sram[idx] != val {
                    self.sram[idx] = val;
                    self.sram_dirty = true;
                }
            }
        } else if addr < 0xD000 {
            self.wram[(addr - 0xC000) as usize] = val;
        } else if addr < 0xE000 {
            let bank = if self.cgb_mode {
                let b = self.svbk & 7;
                if b == 0 { 1usize } else { b as usize }
            } else {
                1usize
            };
            self.wram[bank * 4096 + ((addr - 0xD000) as usize)] = val;
        } else if addr < 0xFE00 {
            let echo = addr - 0x2000;
            if echo < 0xD000 {
                self.wram[(echo - 0xC000) as usize] = val;
            } else {
                let bank = if self.cgb_mode {
                    let b = self.svbk & 7;
                    if b == 0 { 1usize } else { b as usize }
                } else {
                    1usize
                };
                self.wram[bank * 4096 + ((echo - 0xD000) as usize)] = val;
            }
        } else if addr < 0xFEA0 {
            self.ppu.write_oam(addr, val);
        } else if addr < 0xFF00 {
            // Unusable OAM gap
        } else if addr < 0xFF80 {
            self.sync_hardware();
            self.write_io(addr, val);
            self.recompute_next_event();
        } else if addr < 0xFFFF {
            self.hram[(addr - 0xFF80) as usize] = val;
        } else {
            self.ie = val;
        }
    }

    fn read_io(&self, addr: u16) -> u8 {
        match addr {
            0xFF00 => {
                let mut res = 0xC0 | (self.joyp_select & 0x30) | 0x0F;
                if (self.joyp_select & 0x10) == 0 {
                    // D-pad selected (bits 4..7 of self.buttons -> bits 0..3 active-low)
                    if (self.buttons & BTN_RIGHT) != 0 { res &= !0x01; }
                    if (self.buttons & BTN_LEFT) != 0 { res &= !0x02; }
                    if (self.buttons & BTN_UP) != 0 { res &= !0x04; }
                    if (self.buttons & BTN_DOWN) != 0 { res &= !0x08; }
                }
                if (self.joyp_select & 0x20) == 0 {
                    // Action buttons selected (bits 0..3 of self.buttons -> bits 0..3 active-low)
                    if (self.buttons & BTN_A) != 0 { res &= !0x01; }
                    if (self.buttons & BTN_B) != 0 { res &= !0x02; }
                    if (self.buttons & BTN_SELECT) != 0 { res &= !0x04; }
                    if (self.buttons & BTN_START) != 0 { res &= !0x08; }
                }
                res
            }
            0xFF01 => self.sb,
            0xFF02 => self.sc | 0x7E,
            0xFF04 => (self.div_counter >> 8) as u8,
            0xFF05 => self.tima,
            0xFF06 => self.tma,
            0xFF07 => self.tac | 0xF8,
            0xFF0F => self.if_reg | 0xE0,
            0xFF10..=0xFF3F => self.apu.read_reg(addr),
            0xFF40..=0xFF4B | 0xFF4F | 0xFF68..=0xFF6B => self.ppu.read_reg(addr),
            0xFF55 => {
                if self.cgb_mode {
                    if self.hdma_active {
                        self.hdma_remaining & 0x7F
                    } else {
                        0xFF
                    }
                } else {
                    0xFF
                }
            }
            0xFF70 => {
                if self.cgb_mode {
                    0xF8 | (self.svbk & 7)
                } else {
                    0xFF
                }
            }
            _ => 0xFF,
        }
    }

    fn write_io(&mut self, addr: u16, val: u8) {
        match addr {
            0xFF00 => self.joyp_select = val & 0x30,
            0xFF01 => self.sb = val,
            0xFF02 => {
                self.sc = val & 0x83;
                if (val & 0x81) == 0x81 {
                    self.serial_active = true;
                    self.serial_timer = 4096;
                } else {
                    self.serial_active = false;
                }
            }
            0xFF04 => self.div_counter = 0,
            0xFF05 => self.tima = val,
            0xFF06 => self.tma = val,
            0xFF07 => self.tac = val & 0x07,
            0xFF0F => self.if_reg = val & 0x1F,
            0xFF10..=0xFF3F => self.apu.write_reg(addr, val),
            0xFF46 => {
                // OAM DMA transfer: copy 160 bytes from (val << 8) to OAM
                let base = (val as u16) << 8;
                let mut i = 0u16;
                while i < 160 {
                    let b = self.read8_raw(base.wrapping_add(i));
                    self.ppu.oam[i as usize] = b;
                    i += 1;
                }
            }
            0xFF40..=0xFF4B | 0xFF4F | 0xFF68..=0xFF6B => {
                let irqs = self.ppu.write_reg(addr, val);
                self.if_reg |= irqs;
            }
            0xFF51 => {
                if self.cgb_mode { self.hdma_src_hi = val; }
            }
            0xFF52 => {
                if self.cgb_mode { self.hdma_src_lo = val & 0xF0; }
            }
            0xFF53 => {
                if self.cgb_mode { self.hdma_dst_hi = val & 0x1F; }
            }
            0xFF54 => {
                if self.cgb_mode { self.hdma_dst_lo = val & 0xF0; }
            }
            0xFF55 => {
                if self.cgb_mode {
                    if self.hdma_active && (val & 0x80) == 0 {
                        // Cancel active HBlank DMA
                        self.hdma_active = false;
                        self.hdma_remaining |= 0x80;
                    } else {
                        let blocks = ((val & 0x7F) as u16) + 1;
                        let total_bytes = blocks * 16;
                        let mut src = ((self.hdma_src_hi as u16) << 8) | ((self.hdma_src_lo & 0xF0) as u16);
                        let mut dst = 0x8000u16 | (((self.hdma_dst_hi & 0x1F) as u16) << 8) | ((self.hdma_dst_lo & 0xF0) as u16);
                        let mut bi = 0u16;
                        while bi < total_bytes {
                            let byte = self.read8_raw(src);
                            self.ppu.write_vram(dst, byte);
                            src = src.wrapping_add(1);
                            dst = 0x8000u16 | (dst.wrapping_add(1) & 0x1FFF);
                            bi += 1;
                        }
                        self.hdma_src_hi = (src >> 8) as u8;
                        self.hdma_src_lo = (src as u8) & 0xF0;
                        self.hdma_dst_hi = ((dst >> 8) as u8) & 0x1F;
                        self.hdma_dst_lo = (dst as u8) & 0xF0;
                        self.hdma_active = false;
                        self.hdma_remaining = 0xFF;
                        // GDMA takes 32 T-cycles per 16-byte block in normal speed
                        self.cycles += (blocks as u64) * 32;
                    }
                }
            }
            0xFF70 => {
                if self.cgb_mode {
                    self.svbk = val & 7;
                }
            }
            _ => {}
        }
    }

    // Stack push/pop (2 x 4 T-cycles via write8/read8)
    pub fn push16(&mut self, v: u16) {
        self.sp = self.sp.wrapping_sub(1);
        self.write8(self.sp, (v >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        self.write8(self.sp, (v & 0xFF) as u8);
    }

    pub fn pop16(&mut self) -> u16 {
        let lo = self.read8(self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        let hi = self.read8(self.sp) as u16;
        self.sp = self.sp.wrapping_add(1);
        lo | (hi << 8)
    }

    // Halt & Stop
    pub fn do_halt(&mut self) {
        self.sync_hardware();
        if self.ime || ((self.ie & self.if_reg & 0x1F) == 0) {
            self.halted = true;
        }
    }

    pub fn do_stop(&mut self) {
        self.div_counter = 0;
    }

    // ALU helpers (100% SM83 flag-exact)
    pub fn alu_inc(&mut self, v: u8) -> u8 {
        let r = v.wrapping_add(1);
        let mut nf = self.f & FLAG_C;
        if r == 0 { nf |= FLAG_Z; }
        if (v & 0x0F) == 0x0F { nf |= FLAG_H; }
        self.f = nf;
        r
    }

    pub fn alu_dec(&mut self, v: u8) -> u8 {
        let r = v.wrapping_sub(1);
        let mut nf = (self.f & FLAG_C) | FLAG_N;
        if r == 0 { nf |= FLAG_Z; }
        if (v & 0x0F) == 0x00 { nf |= FLAG_H; }
        self.f = nf;
        r
    }

    pub fn alu_add(&mut self, v: u8) {
        let a = self.a;
        let sum = (a as u16) + (v as u16);
        let r = sum as u8;
        let mut nf = 0u8;
        if r == 0 { nf |= FLAG_Z; }
        if ((a & 0x0F) + (v & 0x0F)) > 0x0F { nf |= FLAG_H; }
        if sum > 0xFF { nf |= FLAG_C; }
        self.a = r;
        self.f = nf;
    }

    pub fn alu_adc(&mut self, v: u8) {
        let a = self.a;
        let cy = if (self.f & FLAG_C) != 0 { 1u16 } else { 0u16 };
        let sum = (a as u16) + (v as u16) + cy;
        let r = sum as u8;
        let mut nf = 0u8;
        if r == 0 { nf |= FLAG_Z; }
        if ((a & 0x0F) as u16 + (v & 0x0F) as u16 + cy) > 0x0F { nf |= FLAG_H; }
        if sum > 0xFF { nf |= FLAG_C; }
        self.a = r;
        self.f = nf;
    }

    pub fn alu_sub(&mut self, v: u8) {
        let a = self.a;
        let r = a.wrapping_sub(v);
        let mut nf = FLAG_N;
        if r == 0 { nf |= FLAG_Z; }
        if (a & 0x0F) < (v & 0x0F) { nf |= FLAG_H; }
        if a < v { nf |= FLAG_C; }
        self.a = r;
        self.f = nf;
    }

    pub fn alu_sbc(&mut self, v: u8) {
        let a = self.a;
        let cy = if (self.f & FLAG_C) != 0 { 1i32 } else { 0i32 };
        let diff = (a as i32) - (v as i32) - cy;
        let r = (diff & 0xFF) as u8;
        let mut nf = FLAG_N;
        if r == 0 { nf |= FLAG_Z; }
        if ((a & 0x0F) as i32) - ((v & 0x0F) as i32) - cy < 0 { nf |= FLAG_H; }
        if diff < 0 { nf |= FLAG_C; }
        self.a = r;
        self.f = nf;
    }

    pub fn alu_and(&mut self, v: u8) {
        self.a &= v;
        self.f = FLAG_H | if self.a == 0 { FLAG_Z } else { 0 };
    }

    pub fn alu_xor(&mut self, v: u8) {
        self.a ^= v;
        self.f = if self.a == 0 { FLAG_Z } else { 0 };
    }

    pub fn alu_or(&mut self, v: u8) {
        self.a |= v;
        self.f = if self.a == 0 { FLAG_Z } else { 0 };
    }

    pub fn alu_cp(&mut self, v: u8) {
        let a = self.a;
        let mut nf = FLAG_N;
        if a == v { nf |= FLAG_Z; }
        if (a & 0x0F) < (v & 0x0F) { nf |= FLAG_H; }
        if a < v { nf |= FLAG_C; }
        self.f = nf;
    }

    pub fn alu_add_hl(&mut self, rr: u16) {
        let v_hl = self.hl();
        let sum = (v_hl as u32) + (rr as u32);
        let mut nf = self.f & FLAG_Z;
        if ((v_hl & 0x0FFF) + (rr & 0x0FFF)) > 0x0FFF { nf |= FLAG_H; }
        if sum > 0xFFFF { nf |= FLAG_C; }
        self.set_hl(sum as u16);
        self.f = nf;
    }

    pub fn alu_add_sp(&mut self, e8: u8) -> u16 {
        let sp = self.sp;
        let offset = (e8 as i8) as i16 as u16;
        let res = sp.wrapping_add(offset);
        let mut nf = 0u8;
        if ((sp & 0x000F) + ((e8 as u16) & 0x000F)) > 0x000F { nf |= FLAG_H; }
        if ((sp & 0x00FF) + (e8 as u16)) > 0x00FF { nf |= FLAG_C; }
        self.f = nf;
        res
    }

    pub fn op_rlca(&mut self) {
        let bit7 = (self.a >> 7) & 1;
        self.a = (self.a << 1) | bit7;
        self.f = if bit7 != 0 { FLAG_C } else { 0 };
    }

    pub fn op_rrca(&mut self) {
        let bit0 = self.a & 1;
        self.a = (self.a >> 1) | (bit0 << 7);
        self.f = if bit0 != 0 { FLAG_C } else { 0 };
    }

    pub fn op_rla(&mut self) {
        let old_c = if (self.f & FLAG_C) != 0 { 1u8 } else { 0u8 };
        let bit7 = (self.a >> 7) & 1;
        self.a = (self.a << 1) | old_c;
        self.f = if bit7 != 0 { FLAG_C } else { 0 };
    }

    pub fn op_rra(&mut self) {
        let old_c = if (self.f & FLAG_C) != 0 { 0x80u8 } else { 0u8 };
        let bit0 = self.a & 1;
        self.a = (self.a >> 1) | old_c;
        self.f = if bit0 != 0 { FLAG_C } else { 0 };
    }

    pub fn op_daa(&mut self) {
        let mut a = self.a;
        let mut adj = 0u8;
        let mut carry = (self.f & FLAG_C) != 0;
        if (self.f & FLAG_N) == 0 {
            if carry || a > 0x99 {
                adj |= 0x60;
                carry = true;
            }
            if (self.f & FLAG_H) != 0 || (a & 0x0F) > 0x09 {
                adj |= 0x06;
            }
            a = a.wrapping_add(adj);
        } else {
            if carry {
                adj |= 0x60;
            }
            if (self.f & FLAG_H) != 0 {
                adj |= 0x06;
            }
            a = a.wrapping_sub(adj);
        }
        let mut nf = self.f & FLAG_N;
        if a == 0 { nf |= FLAG_Z; }
        if carry { nf |= FLAG_C; }
        self.a = a;
        self.f = nf;
    }

    // CB prefix ALU helpers
    pub fn cb_rlc(&mut self, v: u8) -> u8 {
        let bit7 = (v >> 7) & 1;
        let r = (v << 1) | bit7;
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit7 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_rrc(&mut self, v: u8) -> u8 {
        let bit0 = v & 1;
        let r = (v >> 1) | (bit0 << 7);
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit0 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_rl(&mut self, v: u8) -> u8 {
        let old_c = if (self.f & FLAG_C) != 0 { 1u8 } else { 0u8 };
        let bit7 = (v >> 7) & 1;
        let r = (v << 1) | old_c;
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit7 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_rr(&mut self, v: u8) -> u8 {
        let old_c = if (self.f & FLAG_C) != 0 { 0x80u8 } else { 0u8 };
        let bit0 = v & 1;
        let r = (v >> 1) | old_c;
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit0 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_sla(&mut self, v: u8) -> u8 {
        let bit7 = (v >> 7) & 1;
        let r = v << 1;
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit7 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_sra(&mut self, v: u8) -> u8 {
        let bit0 = v & 1;
        let r = (v >> 1) | (v & 0x80);
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit0 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_swap(&mut self, v: u8) -> u8 {
        let r = (v << 4) | (v >> 4);
        self.f = if r == 0 { FLAG_Z } else { 0 };
        r
    }

    pub fn cb_srl(&mut self, v: u8) -> u8 {
        let bit0 = v & 1;
        let r = v >> 1;
        self.f = (if r == 0 { FLAG_Z } else { 0 }) | (if bit0 != 0 { FLAG_C } else { 0 });
        r
    }

    pub fn cb_bit(&mut self, bit: u8, v: u8) {
        let zero = (v & (1u8 << bit)) == 0;
        self.f = (self.f & FLAG_C) | FLAG_H | (if zero { FLAG_Z } else { 0 });
    }

    // Interrupt servicing
    pub fn service_interrupts(&mut self) {
        let pending = self.ie & self.if_reg & 0x1F;
        if pending == 0 {
            return;
        }
        if self.halted {
            self.halted = false;
        }
        if !self.ime {
            return;
        }
        self.ime = false;
        self.ime_delay = 0;

        let mut vec_pc = 0x0040u16;
        let mut bit = 0x01u8;
        if (pending & 0x01) != 0 {
            vec_pc = 0x0040;
            bit = 0x01;
        } else if (pending & 0x02) != 0 {
            vec_pc = 0x0048;
            bit = 0x02;
        } else if (pending & 0x04) != 0 {
            vec_pc = 0x0050;
            bit = 0x04;
        } else if (pending & 0x08) != 0 {
            vec_pc = 0x0058;
            bit = 0x08;
        } else if (pending & 0x10) != 0 {
            vec_pc = 0x0060;
            bit = 0x10;
        }
        self.if_reg &= !bit;
        self.cycles += 12; // Interrupt dispatch overhead (12 + 8 push16 = 20 T-cycles)
        let ret_pc = self.pc;
        self.push16(ret_pc);
        self.pc = vec_pc;
    }

    // Called only if static dispatch encounters an uncompiled address (never expected in 100% coverage)
    pub fn on_uncompiled(&mut self) {
        self.uncompiled_hits += 1;
        self.last_uncompiled_bank = self.effective_rom_bank();
        self.last_uncompiled_pc = self.pc;
        // Advance cycles so frame still terminates cleanly for diagnostics
        self.cycles += 1024;
        self.sync_hardware();
    }

    // Run exactly one Game Boy frame (~70,224 T-cycles, ending at VBlank).
    pub fn run_frame(&mut self) {
        self.frame_ready = false;
        self.frame_target = self.cycles + (FRAME_CYCLES as u64);
        self.recompute_next_event();

        let mut safety = 0u32;
        while !self.frame_ready && safety < 200_000 {
            if self.halted {
                // Fast-forward directly to the next hardware event!
                let jump = if self.next_event > self.cycles {
                    self.next_event - self.cycles
                } else {
                    4
                };
                self.cycles += jump;
                self.sync_hardware();
            } else {
                crate::recomp::dispatch::dispatch(self);
            }
            self.service_interrupts();
            safety += 1;
        }
        self.sync_hardware();
        self.total_frames += 1;
    }
}

fn timer_period(tac: u8) -> u32 {
    match tac & 3 {
        0 => 1024,
        1 => 16,
        2 => 64,
        _ => 256,
    }
}
