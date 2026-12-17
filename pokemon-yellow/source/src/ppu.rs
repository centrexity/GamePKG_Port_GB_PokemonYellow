// Cycle-accurate Game Boy / Game Boy Color PPU for Pokemon Yellow.
// 100% safe, dependency-free, GamePKG-scanner-clean Rust.
//
// Supports:
// - Full 16 KiB VRAM (bank 0 tile data/maps + bank 1 CGB tile attributes/tiles)
// - 160-byte OAM with 10-sprite-per-scanline hardware limit
// - Full CGB BG & OBJ color palettes (8x4 RGB555 each via BCPS/BCPD/OCPS/OCPD)
// - DMG grayscale compatibility palettes (BGP/OBP0/OBP1)
// - Scanline modes 2/3/0/1, LY/LYC coincidence, edge-triggered STAT IRQ, VBlank IRQ
// - Window internal line counter (WX/WY) and mid-frame SCX/SCY/BGP raster effects

pub const SCREEN_W: usize = 160;
pub const SCREEN_H: usize = 144;
pub const SCREEN_PIXELS: usize = SCREEN_W * SCREEN_H;

pub const CYCLES_PER_LINE: u32 = 456;
pub const LINES_PER_FRAME: u8 = 154;
pub const MODE2_END: u32 = 80;
pub const MODE3_END: u32 = 252;

// Classic DMG green-tinted/neutral crisp 4-shade palette (0xRRGGBBAA)
const DMG_SHADES: [u32; 4] = [
    0xF8F8F0FF, // White
    0xA8B0A0FF, // Light gray
    0x586058FF, // Dark gray
    0x181818FF, // Black
];

// Hardware-measured Game Boy Color (CGB-001) LCD transfer curve (SameBoy MODERN_BALANCED).
const CGB_CURVE: [u8; 32] = [
    0, 6, 12, 20, 28, 36, 45, 56, 66, 76, 88, 100, 113, 125, 137, 149,
    161, 172, 182, 192, 202, 210, 218, 225, 232, 238, 243, 247, 250, 252, 254, 255,
];

// Precomputed CGB-001 green/blue primary cross-coupling table (`[g5 * 32 + b5]`, gamma 1.6).
// Pure integer O(1) lookup: zero libm/powf imports, exact hardware-calibrated GBC LCD colors.
const CGB_GREEN_MIX: &[u8; 1024] = b"\
\x00\x03\x05\x08\x0C\x0F\x13\x18\x1C\x20\x25\x2A\x30\x35\x3A\x3F\x44\x48\x4D\x51\x55\x58\x5C\x5F\x62\x64\x66\x68\x69\x6A\x6B\x6B\
\x05\x06\x08\x0B\x0E\x11\x14\x19\x1D\x21\x26\x2B\x30\x35\x3A\x3F\x44\x49\x4D\x51\x56\x59\x5C\x5F\x62\x65\x67\x68\x6A\x6A\x6B\x6C\
\x0A\x0B\x0C\x0E\x11\x14\x17\x1B\x1F\x23\x28\x2D\x32\x37\x3C\x41\x46\x4A\x4E\x53\x57\x5A\x5D\x60\x63\x66\x68\x69\x6B\x6B\x6C\x6D\
\x11\x11\x12\x14\x16\x19\x1C\x1F\x23\x27\x2B\x30\x35\x3A\x3E\x43\x48\x4D\x51\x55\x59\x5C\x5F\x62\x65\x68\x6A\x6B\x6D\x6D\x6E\x6F\
\x17\x18\x19\x1A\x1C\x1E\x21\x24\x28\x2B\x2F\x34\x39\x3D\x42\x46\x4B\x50\x54\x58\x5C\x5F\x62\x65\x68\x6A\x6C\x6E\x6F\x70\x71\x71\
\x1E\x1E\x1F\x20\x22\x24\x26\x2A\x2D\x30\x34\x38\x3D\x41\x46\x4A\x4F\x53\x57\x5B\x5F\x62\x65\x68\x6B\x6D\x6F\x71\x72\x73\x73\x74\
\x26\x26\x27\x28\x29\x2B\x2D\x30\x33\x36\x3A\x3D\x42\x46\x4A\x4F\x53\x57\x5B\x5F\x63\x66\x69\x6C\x6E\x71\x73\x74\x75\x76\x77\x77\
\x2F\x2F\x30\x31\x32\x33\x35\x38\x3B\x3D\x41\x45\x49\x4D\x51\x55\x59\x5D\x61\x64\x68\x6B\x6E\x71\x73\x76\x78\x79\x7A\x7B\x7C\x7C\
\x37\x37\x38\x39\x3A\x3B\x3D\x40\x42\x45\x48\x4B\x4F\x53\x57\x5B\x5F\x63\x66\x6A\x6D\x70\x73\x76\x78\x7B\x7D\x7E\x7F\x80\x81\x81\
\x3F\x40\x40\x41\x42\x43\x45\x47\x4A\x4C\x4F\x52\x56\x5A\x5D\x61\x65\x69\x6C\x70\x73\x76\x79\x7B\x7E\x80\x82\x83\x84\x85\x86\x86\
\x4A\x4A\x4A\x4B\x4C\x4D\x4F\x51\x53\x55\x58\x5B\x5F\x62\x66\x69\x6D\x70\x74\x77\x7A\x7D\x80\x82\x85\x87\x89\x8A\x8B\x8C\x8C\x8D\
\x54\x54\x54\x55\x56\x57\x58\x5A\x5C\x5E\x61\x64\x67\x6B\x6E\x71\x75\x78\x7B\x7F\x82\x85\x87\x8A\x8C\x8E\x90\x91\x92\x93\x93\x94\
\x5E\x5F\x5F\x60\x61\x62\x63\x65\x67\x69\x6B\x6E\x71\x74\x77\x7B\x7E\x81\x84\x87\x8A\x8D\x8F\x92\x94\x96\x98\x99\x9A\x9B\x9B\x9C\
\x68\x69\x69\x6A\x6A\x6B\x6D\x6E\x70\x72\x74\x77\x7A\x7D\x80\x83\x87\x8A\x8D\x8F\x92\x95\x97\x9A\x9C\x9E\x9F\xA1\xA2\xA2\xA3\xA3\
\x72\x73\x73\x74\x74\x75\x76\x78\x7A\x7C\x7E\x80\x83\x86\x89\x8C\x8F\x92\x95\x98\x9B\x9D\xA0\xA2\xA4\xA6\xA7\xA8\xA9\xAA\xAB\xAB\
\x7C\x7D\x7D\x7E\x7E\x7F\x80\x82\x83\x85\x87\x8A\x8D\x8F\x92\x95\x98\x9B\x9E\xA0\xA3\xA5\xA8\xAA\xAC\xAE\xAF\xB0\xB1\xB2\xB3\xB3\
\x87\x87\x87\x87\x88\x89\x8A\x8C\x8D\x8F\x91\x93\x96\x98\x9B\x9E\xA1\xA4\xA6\xA9\xAC\xAE\xB0\xB2\xB4\xB6\xB8\xB9\xBA\xBA\xBB\xBB\
\x90\x90\x90\x91\x91\x92\x93\x95\x96\x98\x9A\x9C\x9F\xA1\xA4\xA6\xA9\xAC\xAF\xB1\xB4\xB6\xB8\xBA\xBC\xBE\xBF\xC0\xC1\xC2\xC2\xC3\
\x98\x98\x98\x99\x9A\x9A\x9B\x9D\x9E\xA0\xA2\xA4\xA6\xA9\xAB\xAE\xB1\xB4\xB6\xB9\xBB\xBD\xBF\xC1\xC3\xC5\xC6\xC7\xC8\xC9\xC9\xCA\
\xA0\xA1\xA1\xA1\xA2\xA3\xA4\xA5\xA6\xA8\xAA\xAC\xAE\xB1\xB3\xB6\xB9\xBB\xBE\xC0\xC3\xC5\xC7\xC9\xCA\xCC\xCD\xCF\xCF\xD0\xD1\xD1\
\xA9\xA9\xA9\xAA\xAA\xAB\xAC\xAD\xAF\xB0\xB2\xB4\xB6\xB9\xBB\xBE\xC0\xC3\xC5\xC8\xCA\xCC\xCE\xD0\xD2\xD3\xD5\xD6\xD7\xD7\xD8\xD8\
\xAF\xB0\xB0\xB0\xB1\xB2\xB3\xB4\xB5\xB7\xB8\xBA\xBD\xBF\xC1\xC4\xC6\xC9\xCB\xCE\xD0\xD2\xD4\xD6\xD8\xD9\xDB\xDC\xDC\xDD\xDD\xDE\
\xB6\xB6\xB6\xB7\xB8\xB8\xB9\xBA\xBC\xBD\xBF\xC1\xC3\xC5\xC8\xCA\xCD\xCF\xD1\xD4\xD6\xD8\xDA\xDC\xDE\xDF\xE0\xE1\xE2\xE3\xE3\xE4\
\xBC\xBC\xBC\xBD\xBD\xBE\xBF\xC0\xC1\xC3\xC5\xC6\xC9\xCB\xCD\xD0\xD2\xD5\xD7\xD9\xDB\xDD\xDF\xE1\xE3\xE4\xE6\xE7\xE7\xE8\xE8\xE9\
\xC2\xC2\xC2\xC3\xC3\xC4\xC5\xC6\xC7\xC9\xCA\xCC\xCE\xD1\xD3\xD5\xD8\xDA\xDC\xDE\xE1\xE3\xE5\xE6\xE8\xEA\xEB\xEC\xED\xED\xEE\xEE\
\xC7\xC7\xC7\xC8\xC8\xC9\xCA\xCB\xCC\xCD\xCF\xD1\xD3\xD5\xD8\xDA\xDC\xDF\xE1\xE3\xE5\xE7\xE9\xEB\xED\xEE\xEF\xF0\xF1\xF2\xF2\xF2\
\xCB\xCB\xCB\xCC\xCC\xCD\xCE\xCF\xD0\xD2\xD3\xD5\xD7\xD9\xDC\xDE\xE0\xE3\xE5\xE7\xE9\xEB\xED\xEF\xF0\xF2\xF3\xF4\xF5\xF5\xF6\xF6\
\xCE\xCE\xCF\xCF\xD0\xD0\xD1\xD2\xD4\xD5\xD7\xD8\xDA\xDD\xDF\xE1\xE3\xE6\xE8\xEA\xEC\xEE\xF0\xF2\xF3\xF5\xF6\xF7\xF8\xF8\xF9\xF9\
\xD1\xD1\xD1\xD2\xD2\xD3\xD4\xD5\xD6\xD7\xD9\xDB\xDD\xDF\xE1\xE3\xE6\xE8\xEA\xEC\xEF\xF0\xF2\xF4\xF6\xF7\xF8\xF9\xFA\xFB\xFB\xFB\
\xD3\xD3\xD3\xD3\xD4\xD4\xD5\xD6\xD8\xD9\xDB\xDC\xDE\xE1\xE3\xE5\xE7\xEA\xEC\xEE\xF0\xF2\xF4\xF5\xF7\xF9\xFA\xFB\xFC\xFC\xFD\xFD\
\xD4\xD4\xD5\xD5\xD5\xD6\xD7\xD8\xD9\xDB\xDC\xDE\xE0\xE2\xE4\xE7\xE9\xEB\xED\xEF\xF2\xF3\xF5\xF7\xF9\xFA\xFB\xFC\xFD\xFE\xFE\xFE\
\xD5\xD5\xD5\xD6\xD6\xD7\xD8\xD9\xDA\xDB\xDD\xDF\xE1\xE3\xE5\xE7\xEA\xEC\xEE\xF0\xF2\xF4\xF6\xF8\xF9\xFB\xFC\xFD\xFE\xFE\xFF\xFF";

pub struct Ppu {
    pub vram: Vec<u8>,       // 16384 bytes: [0..8192] = bank 0, [8192..16384] = bank 1
    pub oam: [u8; 160],
    pub vbk: u8,             // VRAM bank (0 or 1)
    pub vram_bank_off: usize,// Cached 0 or 8192

    // LCD control & status registers
    pub lcdc: u8,            // $FF40
    pub stat: u8,            // $FF41 (bits 3..6 writable, bits 0..2 hardware state)
    pub scy: u8,             // $FF42
    pub scx: u8,             // $FF43
    pub ly: u8,              // $FF44
    pub lyc: u8,             // $FF45
    pub bgp: u8,             // $FF47
    pub obp0: u8,            // $FF48
    pub obp1: u8,            // $FF49
    pub wy: u8,              // $FF4A
    pub wx: u8,              // $FF4B

    // CGB color palette RAM + pre-decoded hardware-corrected RGBA caches
    pub bcps: u8,            // $FF68
    pub ocps: u8,            // $FF6A
    pub bg_cram: [u8; 64],   // 8 palettes x 4 colors x 2 bytes (RGB555 little-endian)
    pub obj_cram: [u8; 64],  // 8 palettes x 4 colors x 2 bytes (RGB555 little-endian)
    pub bg_pal_rgba: [u32; 32],
    pub obj_pal_rgba: [u32; 32],
    pub cgb_mode: bool,

    // Timing state
    pub dot: u32,            // 0..455 within current scanline
    pub mode: u8,            // 0=HBlank, 1=VBlank, 2=OAM, 3=Transfer
    pub stat_irq_line: bool, // Edge-triggered STAT IRQ line
    pub window_line: u8,     // Internal window scanline counter
    pub window_wy_triggered: bool,

    // Framebuffer output: 160x144 packed 0xRRGGBBAA words
    pub frame: Vec<u32>,
    pub front_frame: Vec<u32>,
    pub frame_complete: bool,
}

pub fn cgb_rgb555_to_rgba(lo: u8, hi: u8) -> u32 {
    let raw = (lo as u16) | ((hi as u16) << 8);
    let r5 = (raw & 0x1F) as usize;
    let g5 = ((raw >> 5) & 0x1F) as usize;
    let b5 = ((raw >> 10) & 0x1F) as usize;
    let r8 = CGB_CURVE[r5] as u32;
    let g8 = CGB_GREEN_MIX[(g5 << 5) | b5] as u32;
    let b8 = CGB_CURVE[b5] as u32;
    (r8 << 24) | (g8 << 16) | (b8 << 8) | 0xFF
}

impl Ppu {
    pub fn new(cgb_mode: bool) -> Ppu {
        let mut vram = Vec::with_capacity(16384);
        vram.resize(16384, 0u8);
        let mut frame = Vec::with_capacity(SCREEN_PIXELS);
        frame.resize(SCREEN_PIXELS, 0xFFFFFFFF);
        let mut front_frame = Vec::with_capacity(SCREEN_PIXELS);
        front_frame.resize(SCREEN_PIXELS, 0xFFFFFFFF);
        // Initialize CGB BG/OBJ palette RAM to white (0x7FFF) like real CGB boot ROM
        let mut bg_cram = [0u8; 64];
        let mut idx = 0usize;
        while idx < 64 {
            bg_cram[idx] = 0xFF;
            bg_cram[idx + 1] = 0x7F;
            idx += 2;
        }
        let white_rgba = cgb_rgb555_to_rgba(0xFF, 0x7F);
        Ppu {
            vram,
            oam: [0u8; 160],
            vbk: 0,
            vram_bank_off: 0,
            lcdc: 0x91,
            stat: 0x81,
            scy: 0,
            scx: 0,
            ly: 0,
            lyc: 0,
            bgp: 0xFC,
            obp0: 0xFF,
            obp1: 0xFF,
            wy: 0,
            wx: 0,
            bcps: 0,
            ocps: 0,
            bg_cram,
            obj_cram: [0xFFu8; 64],
            bg_pal_rgba: [white_rgba; 32],
            obj_pal_rgba: [white_rgba; 32],
            cgb_mode,
            dot: 0,
            mode: 2,
            stat_irq_line: false,
            window_line: 0,
            window_wy_triggered: false,
            frame,
            front_frame,
            frame_complete: false,
        }
    }

    pub fn read_vram(&self, addr: u16) -> u8 {
        self.vram[self.vram_bank_off + ((addr - 0x8000) as usize)]
    }

    pub fn write_vram(&mut self, addr: u16, val: u8) {
        self.vram[self.vram_bank_off + ((addr - 0x8000) as usize)] = val;
    }

    pub fn read_oam(&self, addr: u16) -> u8 {
        self.oam[(addr - 0xFE00) as usize]
    }

    pub fn write_oam(&mut self, addr: u16, val: u8) {
        self.oam[(addr - 0xFE00) as usize] = val;
    }

    pub fn read_reg(&self, addr: u16) -> u8 {
        match addr {
            0xFF40 => self.lcdc,
            0xFF41 => {
                let lyc_eq = if self.ly == self.lyc { 0x04 } else { 0x00 };
                let mode_bits = if (self.lcdc & 0x80) != 0 { self.mode & 3 } else { 0 };
                0x80 | (self.stat & 0x78) | lyc_eq | mode_bits
            }
            0xFF42 => self.scy,
            0xFF43 => self.scx,
            0xFF44 => {
                if (self.lcdc & 0x80) != 0 {
                    self.ly
                } else {
                    0
                }
            }
            0xFF45 => self.lyc,
            0xFF47 => self.bgp,
            0xFF48 => self.obp0,
            0xFF49 => self.obp1,
            0xFF4A => self.wy,
            0xFF4B => self.wx,
            0xFF4F => 0xFE | (self.vbk & 1),
            0xFF68 => 0x40 | (self.bcps & 0xBF),
            0xFF69 => self.bg_cram[(self.bcps & 0x3F) as usize],
            0xFF6A => 0x40 | (self.ocps & 0xBF),
            0xFF6B => self.obj_cram[(self.ocps & 0x3F) as usize],
            _ => 0xFF,
        }
    }

    pub fn write_reg(&mut self, addr: u16, val: u8) -> u8 {
        let mut irq_bits = 0u8;
        match addr {
            0xFF40 => {
                let was_on = (self.lcdc & 0x80) != 0;
                let now_on = (val & 0x80) != 0;
                self.lcdc = val;
                if was_on && !now_on {
                    // LCD turned off: reset LY, dot, mode 0, window state
                    self.ly = 0;
                    self.dot = 0;
                    self.mode = 0;
                    self.window_line = 0;
                    self.window_wy_triggered = false;
                    self.stat_irq_line = false;
                } else if !was_on && now_on {
                    self.ly = 0;
                    self.dot = 0;
                    self.mode = 2;
                    self.window_line = 0;
                    self.window_wy_triggered = false;
                    irq_bits |= self.update_stat_irq();
                }
            }
            0xFF41 => {
                self.stat = (val & 0x78) | (self.stat & 0x07);
                irq_bits |= self.update_stat_irq();
            }
            0xFF42 => self.scy = val,
            0xFF43 => self.scx = val,
            0xFF44 => {} // LY read-only
            0xFF45 => {
                self.lyc = val;
                irq_bits |= self.update_stat_irq();
            }
            0xFF47 => self.bgp = val,
            0xFF48 => self.obp0 = val,
            0xFF49 => self.obp1 = val,
            0xFF4A => self.wy = val,
            0xFF4B => self.wx = val,
            0xFF4F => {
                if self.cgb_mode {
                    self.vbk = val & 1;
                    self.vram_bank_off = if self.vbk != 0 { 8192usize } else { 0usize };
                }
            }
            0xFF68 => self.bcps = val & 0xBF,
            0xFF69 => {
                let idx = (self.bcps & 0x3F) as usize;
                self.bg_cram[idx] = val;
                let pair = idx & !1usize;
                self.bg_pal_rgba[pair >> 1] =
                    cgb_rgb555_to_rgba(self.bg_cram[pair], self.bg_cram[pair + 1]);
                if (self.bcps & 0x80) != 0 {
                    let next = (self.bcps.wrapping_add(1)) & 0x3F;
                    self.bcps = 0x80 | next;
                }
            }
            0xFF6A => self.ocps = val & 0xBF,
            0xFF6B => {
                let idx = (self.ocps & 0x3F) as usize;
                self.obj_cram[idx] = val;
                let pair = idx & !1usize;
                self.obj_pal_rgba[pair >> 1] =
                    cgb_rgb555_to_rgba(self.obj_cram[pair], self.obj_cram[pair + 1]);
                if (self.ocps & 0x80) != 0 {
                    let next = (self.ocps.wrapping_add(1)) & 0x3F;
                    self.ocps = 0x80 | next;
                }
            }
            _ => {}
        }
        irq_bits
    }

    fn update_stat_irq(&mut self) -> u8 {
        if (self.lcdc & 0x80) == 0 {
            self.stat_irq_line = false;
            return 0;
        }
        let lyc_hit = (self.stat & 0x40) != 0 && self.ly == self.lyc;
        let m2_hit = (self.stat & 0x20) != 0 && self.mode == 2;
        let m1_hit = (self.stat & 0x10) != 0 && self.mode == 1;
        let m0_hit = (self.stat & 0x08) != 0 && self.mode == 0;
        let new_line = lyc_hit || m2_hit || m1_hit || m0_hit;
        let fired = new_line && !self.stat_irq_line;
        self.stat_irq_line = new_line;
        if fired {
            0x02 // IF bit 1 = LCD STAT
        } else {
            0
        }
    }

    // Returns cycles until next PPU mode or scanline boundary.
    pub fn cycles_until_next_event(&self) -> u32 {
        if (self.lcdc & 0x80) == 0 {
            return CYCLES_PER_LINE;
        }
        if self.ly < 144 {
            if self.dot < MODE2_END {
                MODE2_END - self.dot
            } else if self.dot < MODE3_END {
                MODE3_END - self.dot
            } else {
                CYCLES_PER_LINE - self.dot
            }
        } else {
            CYCLES_PER_LINE - self.dot
        }
    }

    // Advance PPU by `t_cycles`. Returns OR'd IF interrupt bits (bit 0 = VBlank, bit 1 = STAT).
    pub fn step(&mut self, mut t_cycles: u32) -> u8 {
        if (self.lcdc & 0x80) == 0 {
            return 0;
        }
        let mut irqs = 0u8;
        while t_cycles > 0 {
            let until = self.cycles_until_next_event();
            let chunk = if t_cycles < until { t_cycles } else { until };
            self.dot += chunk;
            t_cycles -= chunk;

            if self.ly < 144 {
                if self.dot == MODE2_END && self.mode == 2 {
                    self.mode = 3;
                    irqs |= self.update_stat_irq();
                } else if self.dot == MODE3_END && self.mode == 3 {
                    self.render_scanline();
                    self.mode = 0;
                    irqs |= self.update_stat_irq();
                } else if self.dot >= CYCLES_PER_LINE {
                    self.dot -= CYCLES_PER_LINE;
                    self.ly += 1;
                    if self.ly == 144 {
                        self.mode = 1;
                        irqs |= 0x01; // VBlank IRQ
                        irqs |= self.update_stat_irq();
                        // Copy completed frame to front buffer
                        self.front_frame.copy_from_slice(&self.frame);
                        self.frame_complete = true;
                    } else {
                        self.mode = 2;
                        irqs |= self.update_stat_irq();
                    }
                }
            } else if self.dot >= CYCLES_PER_LINE {
                self.dot -= CYCLES_PER_LINE;
                self.ly += 1;
                if self.ly >= LINES_PER_FRAME {
                    self.ly = 0;
                    self.mode = 2;
                    self.window_line = 0;
                    self.window_wy_triggered = false;
                }
                irqs |= self.update_stat_irq();
            }
        }
        irqs
    }

    fn bg_color(&self, palette_idx: u8, color_id: u8) -> u32 {
        if self.cgb_mode {
            self.bg_pal_rgba[((palette_idx as usize) << 2) | (color_id as usize)]
        } else {
            let shade = (self.bgp >> (color_id * 2)) & 3;
            DMG_SHADES[shade as usize]
        }
    }

    fn obj_color(&self, cgb_pal: u8, dmg_pal_reg: u8, color_id: u8) -> u32 {
        if self.cgb_mode {
            self.obj_pal_rgba[((cgb_pal as usize) << 2) | (color_id as usize)]
        } else {
            let shade = (dmg_pal_reg >> (color_id * 2)) & 3;
            DMG_SHADES[shade as usize]
        }
    }

    fn render_scanline(&mut self) {
        let line = self.ly as usize;
        if line >= SCREEN_H {
            return;
        }
        let row_base = line * SCREEN_W;
        let mut bg_color_ids = [0u8; SCREEN_W];
        let mut bg_priorities = [false; SCREEN_W];

        let bg_master_enable = (self.lcdc & 0x01) != 0;
        let win_enable = (self.lcdc & 0x20) != 0 && (self.cgb_mode || bg_master_enable);
        let unsigned_tiles = (self.lcdc & 0x10) != 0;

        if self.ly == self.wy {
            self.window_wy_triggered = true;
        }
        let win_active_line = win_enable && self.window_wy_triggered && self.wx <= 166;
        let win_start_x = (self.wx as i32) - 7;
        let bg_end_x = if win_active_line {
            if win_start_x <= 0 {
                0usize
            } else if win_start_x >= SCREEN_W as i32 {
                SCREEN_W
            } else {
                win_start_x as usize
            }
        } else {
            SCREEN_W
        };

        let bg_map_base: usize = if (self.lcdc & 0x08) != 0 { 0x1C00 } else { 0x1800 };
        let win_map_base: usize = if (self.lcdc & 0x40) != 0 { 0x1C00 } else { 0x1800 };
        let dmg_bg_lut = [
            DMG_SHADES[(self.bgp & 3) as usize],
            DMG_SHADES[((self.bgp >> 2) & 3) as usize],
            DMG_SHADES[((self.bgp >> 4) & 3) as usize],
            DMG_SHADES[((self.bgp >> 6) & 3) as usize],
        ];

        // 1. Tile-batched BG span `[0..bg_end_x)` (fetches tile + attrs ONCE per 8-pixel tile!)
        if !self.cgb_mode && !bg_master_enable {
            let mut x = 0usize;
            while x < SCREEN_W {
                self.frame[row_base + x] = DMG_SHADES[0];
                x += 1;
            }
        } else {
            let bg_py = self.ly.wrapping_add(self.scy);
            let bg_tile_row_off = bg_map_base + ((bg_py >> 3) as usize) * 32;
            let bg_fine_y_norm = bg_py & 7;
            let mut x = 0usize;
            while x < bg_end_x {
                let px = (x as u8).wrapping_add(self.scx);
                let tile_col = (px >> 3) as usize;
                let map_off = bg_tile_row_off + tile_col;
                let tile_num = self.vram[map_off];
                let attr = if self.cgb_mode { self.vram[8192 + map_off] } else { 0u8 };
                let pal_base = ((attr & 0x07) as usize) << 2;
                let tile_bank = if self.cgb_mode && (attr & 0x08) != 0 { 8192usize } else { 0usize };
                let flip_x = self.cgb_mode && (attr & 0x20) != 0;
                let flip_y = self.cgb_mode && (attr & 0x40) != 0;
                let bg_prio = self.cgb_mode && (attr & 0x80) != 0;
                let fine_y = if flip_y { 7 - bg_fine_y_norm } else { bg_fine_y_norm };
                let tile_addr = if unsigned_tiles {
                    (tile_num as usize) * 16
                } else {
                    (0x1000i32 + ((tile_num as i8) as i32) * 16) as usize
                };
                let row_ptr = tile_bank + tile_addr + (fine_y as usize) * 2;
                let b0 = self.vram[row_ptr];
                let b1 = self.vram[row_ptr + 1];

                let start_fine = (px & 7) as usize;
                let max_in_tile = 8 - start_fine;
                let rem_span = bg_end_x - x;
                let count = if max_in_tile < rem_span { max_in_tile } else { rem_span };
                let mut k = 0usize;
                while k < count {
                    let fx = start_fine + k;
                    let shift = if flip_x { fx } else { 7 - fx };
                    let cid = (((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1)) as usize;
                    let dst_x = x + k;
                    bg_color_ids[dst_x] = cid as u8;
                    bg_priorities[dst_x] = bg_prio;
                    self.frame[row_base + dst_x] = if self.cgb_mode {
                        self.bg_pal_rgba[pal_base | cid]
                    } else {
                        dmg_bg_lut[cid]
                    };
                    k += 1;
                }
                x += count;
            }

            // 2. Tile-batched Window span `[bg_end_x..SCREEN_W)`
            if bg_end_x < SCREEN_W {
                let win_py = self.window_line;
                let win_tile_row_off = win_map_base + ((win_py >> 3) as usize) * 32;
                let win_fine_y_norm = win_py & 7;
                let mut wx_pos = bg_end_x;
                while wx_pos < SCREEN_W {
                    let px = ((wx_pos as i32) - win_start_x) as u8;
                    let tile_col = (px >> 3) as usize;
                    let map_off = win_tile_row_off + tile_col;
                    let tile_num = self.vram[map_off];
                    let attr = if self.cgb_mode { self.vram[8192 + map_off] } else { 0u8 };
                    let pal_base = ((attr & 0x07) as usize) << 2;
                    let tile_bank = if self.cgb_mode && (attr & 0x08) != 0 { 8192usize } else { 0usize };
                    let flip_x = self.cgb_mode && (attr & 0x20) != 0;
                    let flip_y = self.cgb_mode && (attr & 0x40) != 0;
                    let bg_prio = self.cgb_mode && (attr & 0x80) != 0;
                    let fine_y = if flip_y { 7 - win_fine_y_norm } else { win_fine_y_norm };
                    let tile_addr = if unsigned_tiles {
                        (tile_num as usize) * 16
                    } else {
                        (0x1000i32 + ((tile_num as i8) as i32) * 16) as usize
                    };
                    let row_ptr = tile_bank + tile_addr + (fine_y as usize) * 2;
                    let b0 = self.vram[row_ptr];
                    let b1 = self.vram[row_ptr + 1];

                    let start_fine = (px & 7) as usize;
                    let max_in_tile = 8 - start_fine;
                    let rem_span = SCREEN_W - wx_pos;
                    let count = if max_in_tile < rem_span { max_in_tile } else { rem_span };
                    let mut k = 0usize;
                    while k < count {
                        let fx = start_fine + k;
                        let shift = if flip_x { fx } else { 7 - fx };
                        let cid = (((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1)) as usize;
                        let dst_x = wx_pos + k;
                        bg_color_ids[dst_x] = cid as u8;
                        bg_priorities[dst_x] = bg_prio;
                        self.frame[row_base + dst_x] = if self.cgb_mode {
                            self.bg_pal_rgba[pal_base | cid]
                        } else {
                            dmg_bg_lut[cid]
                        };
                        k += 1;
                    }
                    wx_pos += count;
                }
                self.window_line = self.window_line.wrapping_add(1);
            }
        }

        // Sprites (OBJ)
        if (self.lcdc & 0x02) == 0 {
            return;
        }
        let sprite_h: i32 = if (self.lcdc & 0x04) != 0 { 16 } else { 8 };
        let cur_y = self.ly as i32;

        // Collect up to 10 visible OAM entries on this scanline in OAM order
        let mut visible = [0usize; 10];
        let mut vis_count = 0usize;
        let mut oam_idx = 0usize;
        while oam_idx < 40 && vis_count < 10 {
            let sy = (self.oam[oam_idx * 4] as i32) - 16;
            if cur_y >= sy && cur_y < sy + sprite_h {
                visible[vis_count] = oam_idx;
                vis_count += 1;
            }
            oam_idx += 1;
        }

        // On DMG, lower X wins; ties broken by lower OAM index.
        // On CGB, lower OAM index ALWAYS wins!
        // Draw from lowest priority to highest priority (reverse order) so higher priority overwrites.
        if !self.cgb_mode && vis_count > 1 {
            // Stable insertion sort by X ascending (ties keep OAM order)
            let mut i = 1usize;
            while i < vis_count {
                let key = visible[i];
                let key_x = self.oam[key * 4 + 1];
                let mut j = i;
                while j > 0 && self.oam[visible[j - 1] * 4 + 1] > key_x {
                    visible[j] = visible[j - 1];
                    j -= 1;
                }
                visible[j] = key;
                i += 1;
            }
        }

        let mut vi = vis_count;
        while vi > 0 {
            vi -= 1;
            let slot = visible[vi];
            let sy = (self.oam[slot * 4] as i32) - 16;
            let sx = (self.oam[slot * 4 + 1] as i32) - 8;
            let mut tile_num = self.oam[slot * 4 + 2];
            let flags = self.oam[slot * 4 + 3];

            let obj_behind_bg = (flags & 0x80) != 0;
            let flip_y = (flags & 0x40) != 0;
            let flip_x = (flags & 0x20) != 0;
            let dmg_pal = if (flags & 0x10) != 0 {
                self.obp1
            } else {
                self.obp0
            };
            let tile_bank = if self.cgb_mode && (flags & 0x08) != 0 {
                8192usize
            } else {
                0usize
            };
            let cgb_pal = flags & 0x07;

            let mut row = cur_y - sy;
            if flip_y {
                row = (sprite_h - 1) - row;
            }
            if sprite_h == 16 {
                tile_num &= 0xFE;
                if row >= 8 {
                    tile_num |= 0x01;
                    row -= 8;
                }
            }

            let tile_addr = (tile_num as usize) * 16 + (row as usize) * 2;
            let b0 = self.vram[tile_bank + tile_addr];
            let b1 = self.vram[tile_bank + tile_addr + 1];

            let mut col = 0i32;
            while col < 8 {
                let px = sx + col;
                if px >= 0 && px < SCREEN_W as i32 {
                    let bit_idx = if flip_x { col } else { 7 - col };
                    let color_id = ((b0 >> bit_idx) & 1) | (((b1 >> bit_idx) & 1) << 1);
                    if color_id != 0 {
                        let pxu = px as usize;
                        // Priority rules:
                        // On CGB: if LCDC bit 0 == 0, OBJ always has priority over BG!
                        // Otherwise BG wins if bg_color_id != 0 AND (obj_behind_bg OR bg_priority).
                        let bg_wins = if self.cgb_mode {
                            bg_master_enable
                                && bg_color_ids[pxu] != 0
                                && (obj_behind_bg || bg_priorities[pxu])
                        } else {
                            obj_behind_bg && bg_color_ids[pxu] != 0
                        };
                        if !bg_wins {
                            self.frame[row_base + pxu] = self.obj_color(cgb_pal, dmg_pal, color_id);
                        }
                    }
                }
                col += 1;
            }
        }
    }
}
