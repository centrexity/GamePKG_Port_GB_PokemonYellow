// 100% Pure Rust SM83 Static Recompiler for Pokemon Yellow (UE) [C][!]
//
// Reads a clean Pokemon Yellow (UE) [C][!] ROM (SHA-1 cc7d03262ebfaf2f06772c1a480c7d9d5f4a38e1),
// discovers all reachable SM83 code blocks and indirect jump/script/predef/hidden-event tables
// across all 64 banks, and emits dependency-free, GamePKG-scanner-clean native Rust modules
// into `pokemon-yellow/source/src/recomp/`.
//
// Zero SM83 opcode fetch or decoding happens at runtime.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs;
use std::path::PathBuf;

const ROM_SIZE: usize = 1024 * 1024;
const BANK_SIZE: usize = 0x4000;
const NUM_BANKS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CodeAddr {
    bank: u8,
    pc: u16,
}

impl CodeAddr {
    fn new(bank: u8, pc: u16) -> Self {
        let b = if pc < 0x4000 { 0 } else { bank };
        Self { bank: b, pc }
    }
}

fn rom_off(bank: u8, pc: u16) -> Option<usize> {
    if pc < 0x4000 {
        Some(pc as usize)
    } else if pc < 0x8000 && (bank as usize) < NUM_BANKS {
        Some((bank as usize) * BANK_SIZE + ((pc - 0x4000) as usize))
    } else {
        None
    }
}

fn rom_u8(rom: &[u8], bank: u8, pc: u16) -> u8 {
    rom_off(bank, pc).map(|o| rom[o]).unwrap_or(0)
}

fn rom_u16(rom: &[u8], bank: u8, pc: u16) -> u16 {
    let lo = rom_u8(rom, bank, pc) as u16;
    let hi = rom_u8(rom, bank, pc.wrapping_add(1)) as u16;
    lo | (hi << 8)
}

fn is_invalid_opcode(op: u8) -> bool {
    matches!(
        op,
        0xD3 | 0xDB | 0xDD | 0xE3 | 0xE4 | 0xEB | 0xEC | 0xED | 0xF4 | 0xFC | 0xFD
    )
}

fn instr_len(op: u8) -> u16 {
    match op {
        0x01 | 0x08 | 0x11 | 0x21 | 0x31 | 0xC2 | 0xC3 | 0xC4 | 0xCA | 0xCC | 0xCD | 0xD2
        | 0xD4 | 0xDA | 0xDC | 0xEA | 0xFA => 3,
        0x06 | 0x0E | 0x10 | 0x16 | 0x18 | 0x1E | 0x20 | 0x26 | 0x28 | 0x2E | 0x30 | 0x36
        | 0x38 | 0x3E | 0xC6 | 0xCB | 0xCE | 0xD6 | 0xDE | 0xE0 | 0xE6 | 0xE8 | 0xEE | 0xF0
        | 0xF6 | 0xF8 | 0xFE => 2,
        _ => 1,
    }
}

#[derive(Clone, Copy, Debug)]
struct Decoded {
    pc: u16,
    op: u8,
    b1: u8,
    b2: u8,
    len: u16,
}

impl Decoded {
    fn imm16(&self) -> u16 {
        (self.b1 as u16) | ((self.b2 as u16) << 8)
    }

    fn rel_target(&self) -> u16 {
        self.pc
            .wrapping_add(self.len)
            .wrapping_add((self.b1 as i8) as i16 as u16)
    }

    fn next_pc(&self) -> u16 {
        self.pc.wrapping_add(self.len)
    }

    fn ends_block(&self) -> bool {
        matches!(
            self.op,
            0x18 | 0x20
                | 0x28
                | 0x30
                | 0x38
                | 0xC0
                | 0xC2
                | 0xC3
                | 0xC4
                | 0xC7
                | 0xC8
                | 0xC9
                | 0xCA
                | 0xCC
                | 0xCD
                | 0xCF
                | 0xD0
                | 0xD2
                | 0xD4
                | 0xD7
                | 0xD8
                | 0xD9
                | 0xDA
                | 0xDC
                | 0xDF
                | 0xE7
                | 0xE9
                | 0xEF
                | 0xF7
                | 0xFF
                | 0x76
                | 0x10
        )
    }

    fn is_unconditional_terminator(&self) -> bool {
        matches!(
            self.op,
            0x18 | 0xC3 | 0xC9 | 0xD9 | 0xE9 | 0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF
        )
    }
}

fn decode(rom: &[u8], bank: u8, pc: u16) -> Option<Decoded> {
    if pc >= 0x8000 {
        return None;
    }
    let op = rom_u8(rom, bank, pc);
    if is_invalid_opcode(op) {
        return None;
    }
    let len = instr_len(op);
    if pc < 0x4000 && pc + len > 0x4000 {
        return None;
    }
    if pc >= 0x4000 && pc + len > 0x8000 {
        return None;
    }
    let b1 = if len >= 2 {
        rom_u8(rom, bank, pc + 1)
    } else {
        0
    };
    let b2 = if len >= 3 {
        rom_u8(rom, bank, pc + 2)
    } else {
        0
    };
    Some(Decoded {
        pc,
        op,
        b1,
        b2,
        len,
    })
}

// Find byte sequence in a specific bank, returning its GB address.
fn find_pattern_in_bank(rom: &[u8], bank: u8, pat: &[u8]) -> Option<u16> {
    let base_off = (bank as usize) * BANK_SIZE;
    let slice = &rom[base_off..base_off + BANK_SIZE];
    let base_pc: u16 = if bank == 0 { 0x0000 } else { 0x4000 };
    for i in 0..=slice.len().saturating_sub(pat.len()) {
        if &slice[i..i + pat.len()] == pat {
            return Some(base_pc + i as u16);
        }
    }
    None
}

// Key Bank 0 / ROM helper addresses auto-located from the Pokemon Yellow ROM.
#[derive(Debug, Default)]
struct KnownSyms {
    bankswitch_common: u16,
    bankswitch: u16,
    bankswitch_home: u16,
    bankswitch_back: u16,
    jump_to_address: u16,
    predef: u16,
    predef_pointers_bank: u8,
    predef_pointers_addr: u16,
    call_func_in_table: u16,
    map_header_banks_bank: u8,
    map_header_banks_addr: u16,
    map_header_ptrs_bank: u8,
    map_header_ptrs_addr: u16,
    text_cmd_jump_table: u16,
    text_predefs_addr: u16,
    hidden_event_maps_bank: u8,
    hidden_event_maps_addr: u16,
    npc_move_tables_addr: u16,
    print_text: u16,
    far_print_text: u16,
    print_text_internal: u16,
    audio_play_targets: Vec<(u8, u16)>,
}

fn locate_known_syms(rom: &[u8]) -> KnownSyms {
    let mut s = KnownSyms::default();

    // BankswitchCommon: E0 B8 EA 00 20 C9 (ldh [hLoadedROMBank], a; ld [rROMB], a; ret)
    // Wait: find hLoadedROMBank byte from VBlank or BankswitchCommon pattern:
    // ldh [a8], a (E0 xx); ld [$2000], a (EA 00 20); ret (C9)
    for i in 0x0150..0x3FF0 {
        if rom[i] == 0xE0
            && rom[i + 2] == 0xEA
            && rom[i + 3] == 0x00
            && rom[i + 4] == 0x20
            && rom[i + 5] == 0xC9
        {
            let h_loaded_bank = rom[i + 1];
            // Check Bankswitch immediately follows: F0 h_loaded_bank F5 78 E0 h_loaded_bank EA 00 20 CD .. .. C1 78 E0 h_loaded_bank EA 00 20 C9 E9
            if rom[i + 6] == 0xF0
                && rom[i + 7] == h_loaded_bank
                && rom[i + 8] == 0xF5
                && rom[i + 9] == 0x78
            {
                s.bankswitch_common = i as u16;
                s.bankswitch = (i + 6) as u16;
                // JumpToAddress is right after Bankswitch (len 20 -> i+26)
                for j in (i + 10)..(i + 35) {
                    if rom[j] == 0xE9 {
                        s.jump_to_address = j as u16;
                        break;
                    }
                }
                break;
            }
        }
    }

    // BankswitchHome: ld [wBankswitchHomeTemp], a; ldh a, [hLoadedROMBank]; ld [wBankswitchHomeSavedROMBank], a; ld a, [wBankswitchHomeTemp]; call BankswitchCommon; ret
    let bsc_lo = (s.bankswitch_common & 0xFF) as u8;
    let bsc_hi = (s.bankswitch_common >> 8) as u8;
    for i in 0x0150..0x3FE0 {
        if rom[i] == 0xEA
            && rom[i + 3] == 0xF0
            && rom[i + 5] == 0xEA
            && rom[i + 8] == 0xFA
            && rom[i + 9] == rom[i + 1]
            && rom[i + 10] == rom[i + 2]
            && rom[i + 11] == 0xCD
            && rom[i + 12] == bsc_lo
            && rom[i + 13] == bsc_hi
            && rom[i + 14] == 0xC9
        {
            s.bankswitch_home = i as u16;
            s.bankswitch_back = (i + 15) as u16;
            break;
        }
    }

    // CallFunctionInTable: E5 D5 C5 87 16 00 5F 19 2A 66 6F 11 .. .. D5 E9
    if let Some(addr) = find_pattern_in_bank(
        rom,
        0,
        &[0xE5, 0xD5, 0xC5, 0x87, 0x16, 0x00, 0x5F, 0x19, 0x2A, 0x66, 0x6F, 0x11],
    ) {
        s.call_func_in_table = addr;
    }

    // Predef: look for `ld [wPredefID], a; ldh a, [hLoadedROMBank]; ld [wPredefParentBank], a; push af; ld a, BANK(GetPredefPointer); ldh [hLoadedROMBank], a; ld [rROMB], a; call GetPredefPointer`
    for i in 0x0150..0x3FD0 {
        if rom[i] == 0xEA
            && rom[i + 3] == 0xF0
            && rom[i + 5] == 0xEA
            && rom[i + 8] == 0xF5
            && rom[i + 9] == 0x3E
            && rom[i + 11] == 0xE0
            && rom[i + 13] == 0xEA
            && rom[i + 14] == 0x00
            && rom[i + 15] == 0x20
            && rom[i + 16] == 0xCD
        {
            s.predef = i as u16;
            let gp_bank = rom[i + 10];
            let gp_addr = (rom[i + 17] as u16) | ((rom[i + 18] as u16) << 8);
            s.predef_pointers_bank = gp_bank;
            // Inside GetPredefPointer, look for `ld hl, PredefPointers; ld de, 0` (21 lo hi 11 00 00)
            for off in 0..48u16 {
                let p = gp_addr + off;
                if rom_u8(rom, gp_bank, p) == 0x21
                    && rom_u8(rom, gp_bank, p + 3) == 0x11
                    && rom_u8(rom, gp_bank, p + 4) == 0x00
                    && rom_u8(rom, gp_bank, p + 5) == 0x00
                {
                    s.predef_pointers_addr = rom_u16(rom, gp_bank, p + 1);
                    break;
                }
            }
            break;
        }
    }

    // SwitchToMapRomBank: E5 C5 4F 06 00 3E BANK CD bankswitch_home_lo hi 21 addr_lo addr_hi 09 7E E0 ..
    let bsh_lo = (s.bankswitch_home & 0xFF) as u8;
    let bsh_hi = (s.bankswitch_home >> 8) as u8;
    for i in 0x0150..0x3FD0 {
        if rom[i] == 0xE5
            && rom[i + 1] == 0xC5
            && rom[i + 2] == 0x4F
            && rom[i + 3] == 0x06
            && rom[i + 4] == 0x00
            && rom[i + 5] == 0x3E
            && rom[i + 7] == 0xCD
            && rom[i + 8] == bsh_lo
            && rom[i + 9] == bsh_hi
            && rom[i + 10] == 0x21
        {
            s.map_header_banks_bank = rom[i + 6];
            s.map_header_banks_addr = (rom[i + 11] as u16) | ((rom[i + 12] as u16) << 8);
            // GetMapHeaderPointer immediately follows! Look for `ld a, BANK(MapHeaderPointers); call BankswitchCommon; push de; ld a, [wCurMap]; ld e, a; ld d, 0; ld hl, MapHeaderPointers`
            for j in (i + 15)..(i + 60) {
                if rom[j] == 0x3E
                    && rom[j + 2] == 0xCD
                    && rom[j + 3] == bsc_lo
                    && rom[j + 4] == bsc_hi
                    && rom[j + 5] == 0xD5
                    && rom[j + 6] == 0xFA
                    && rom[j + 9] == 0x5F
                    && rom[j + 10] == 0x16
                    && rom[j + 11] == 0x00
                    && rom[j + 12] == 0x21
                {
                    s.map_header_ptrs_bank = rom[j + 1];
                    s.map_header_ptrs_addr = (rom[j + 13] as u16) | ((rom[j + 14] as u16) << 8);
                    break;
                }
            }
            break;
        }
    }

    // TextCommandJumpTable: in home/text.asm: `ld hl, TextCommandJumpTable; push bc; add a; ld b, 0; ld c, a; add hl, bc; pop bc; ld a, [hli]; ld h, [hl]; ld l, a; jp hl`
    // 21 lo hi C5 87 06 00 4F 09 C1 2A 66 6F E9
    for i in 0x0150..0x3FE0 {
        if rom[i] == 0x21
            && rom[i + 3] == 0xC5
            && rom[i + 4] == 0x87
            && rom[i + 5] == 0x06
            && rom[i + 6] == 0x00
            && rom[i + 7] == 0x4F
            && rom[i + 8] == 0x09
            && rom[i + 9] == 0xC1
            && rom[i + 10] == 0x2A
            && rom[i + 11] == 0x66
            && rom[i + 12] == 0x6F
            && rom[i + 13] == 0xE9
        {
            s.text_cmd_jump_table = (rom[i + 1] as u16) | ((rom[i + 2] as u16) << 8);
            break;
        }
    }

    // TextPredefs: in home/predef_text.asm:
    // PrintPredefTextID: ldh [hTextID], a (E0 xx); ld hl, TextPredefs (21 lo hi); call SetMapTextPointer (CD .. ..); ld hl, wTextPredefFlag (21 .. ..); set 0, [hl] (CB C6)
    for i in 0x0150..0x3FE0 {
        if rom[i] == 0xE0
            && rom[i + 2] == 0x21
            && rom[i + 5] == 0xCD
            && rom[i + 8] == 0x21
            && rom[i + 11] == 0xCB
            && rom[i + 12] == 0xC6
        {
            s.text_predefs_addr = (rom[i + 3] as u16) | ((rom[i + 4] as u16) << 8);
            break;
        }
    }

    // NPCMovementScriptPointerTables: in home/npc_movement.asm:
    // dec a (3D); add a (87); ld d, 0 (16 00); ld e, a (5F); ld hl, .NPCMovementScriptPointerTables (21 lo hi); add hl, de (19); ld a, [hli] (2A); ld h, [hl] (66); ld l, a (6F)
    for i in 0x0150..0x3FE0 {
        if rom[i] == 0x3D
            && rom[i + 1] == 0x87
            && rom[i + 2] == 0x16
            && rom[i + 3] == 0x00
            && rom[i + 4] == 0x5F
            && rom[i + 5] == 0x21
            && rom[i + 8] == 0x19
            && rom[i + 9] == 0x2A
            && rom[i + 10] == 0x66
            && rom[i + 11] == 0x6F
        {
            s.npc_move_tables_addr = (rom[i + 6] as u16) | ((rom[i + 7] as u16) << 8);
            break;
        }
    }

    // DetermineAudioFunction: in home/audio.asm:
    // cp BANK1 (FE 02); jr nz, +6 (20 06); ld a, b (78); call Audio1_PlaySound (CD lo hi); jr ..
    // cp BANK2 (FE 08); jr nz, +6 (20 06); ld a, b (78); call Audio2_PlaySound (CD lo hi); jr ..
    // cp BANK3 (FE 1F); jr nz, +6 (20 06); ld a, b (78); call Audio3_PlaySound (CD lo hi); jr ..
    // ld a, b (78); call Audio4_PlaySound (CD lo hi)
    for i in 0x0150..0x3FC0 {
        if rom[i] == 0xFE
            && rom[i + 1] == 0x02
            && rom[i + 2] == 0x20
            && rom[i + 4] == 0x78
            && rom[i + 5] == 0xCD
        {
            let a1 = (rom[i + 6] as u16) | ((rom[i + 7] as u16) << 8);
            s.audio_play_targets.push((0x02, a1));
            // Parse the next 3 checks
            let mut p = i + 10;
            for &expected_bank in &[0x08u8, 0x1Fu8] {
                if rom[p] == 0xFE && rom[p + 1] == expected_bank && rom[p + 4] == 0x78 && rom[p + 5] == 0xCD {
                    let a = (rom[p + 6] as u16) | ((rom[p + 7] as u16) << 8);
                    s.audio_play_targets.push((expected_bank, a));
                    p += 10;
                }
            }
            if rom[p] == 0x78 && rom[p + 1] == 0xCD {
                let a4 = (rom[p + 2] as u16) | ((rom[p + 3] as u16) << 8);
                s.audio_play_targets.push((0x20, a4));
            }
            break;
        }
    }

    // HiddenEventMaps: in CheckForHiddenEvent (bank $3C):
    // ld hl, HiddenEventMaps (21 lo hi); ld de, 3 (11 03 00); ld a, [wCurMap] (FA .. ..); call IsInArray (CD .. ..)
    for bank in 1..NUM_BANKS as u8 {
        let base = (bank as usize) * BANK_SIZE;
        let sl = &rom[base..base + BANK_SIZE];
        for i in 0..sl.len().saturating_sub(12) {
            if sl[i] == 0x21
                && sl[i + 3] == 0x11
                && sl[i + 4] == 0x03
                && sl[i + 5] == 0x00
                && sl[i + 6] == 0xFA
                && sl[i + 9] == 0xCD
            {
                let tbl = (sl[i + 1] as u16) | ((sl[i + 2] as u16) << 8);
                if tbl >= 0x4000 && tbl < 0x7F00 {
                    s.hidden_event_maps_bank = bank;
                    s.hidden_event_maps_addr = tbl;
                    break;
                }
            }
        }
        if s.hidden_event_maps_bank != 0 {
            break;
        }
    }

    // PrintText / FarPrintText / PrintTextInternal in Bank 0:
    // PrintText ends with `E1 01 B9 C4 C3 lo hi` (pop hl; ld bc, $C4B9; jp PrintTextInternal)
    // and starts 16 bytes before `E1` (`E5 3E 01 EA .. .. CD .. .. CD .. .. CD .. .. E1 01 B9 C4 C3`)
    for i in 0x0150..0x3FD0 {
        if rom[i] == 0xE5
            && rom[i + 1] == 0x3E
            && rom[i + 2] == 0x01
            && rom[i + 3] == 0xEA
            && rom[i + 6] == 0xCD
            && rom[i + 9] == 0xCD
            && rom[i + 12] == 0xCD
            && rom[i + 15] == 0xE1
            && rom[i + 16] == 0x01
            && rom[i + 19] == 0xC3
        {
            s.print_text = i as u16;
            s.print_text_internal = (rom[i + 20] as u16) | ((rom[i + 21] as u16) << 8);
            // FarPrintText immediately follows PrintText (`F0 B8 F5 78 CD .. .. CD pt_lo pt_hi`)
            let fpt = i + 22;
            if rom[fpt] == 0xF0 && rom[fpt + 2] == 0xF5 && rom[fpt + 3] == 0x78 && rom[fpt + 7] == 0xCD {
                s.far_print_text = fpt as u16;
            }
            break;
        }
    }

    s
}

// Walk a Pokemon Yellow text command stream at `(bank, start_pc)` to find any `TX_ASM` ($08) code entry.
fn scan_text_script_for_asm(rom: &[u8], bank: u8, start_pc: u16) -> Option<u16> {
    let limit: u16 = if bank == 0 { 0x3FF8 } else { 0x7FF8 };
    if start_pc < 0x0150 || start_pc >= limit {
        return None;
    }
    let mut pc = start_pc;
    for _ in 0..16 {
        if pc >= limit {
            return None;
        }
        let cmd = rom_u8(rom, bank, pc);
        match cmd {
            0x08 => {
                // TX_ASM: SM83 machine code starts immediately at pc + 1!
                let code_pc = pc + 1;
                if looks_like_code(rom, bank, code_pc) {
                    return Some(code_pc);
                }
                return None;
            }
            0x50 | 0x57 | 0x58 => return None, // TX_END / done / prompt
            0x00 => {
                // TX_START: inline string until terminator ($50, $57, $58)
                pc += 1;
                let mut found_term = false;
                for _ in 0..256 {
                    if pc >= limit {
                        return None;
                    }
                    let ch = rom_u8(rom, bank, pc);
                    pc += 1;
                    if ch == 0x50 {
                        found_term = true;
                        break;
                    }
                    if ch == 0x57 || ch == 0x58 {
                        return None;
                    }
                }
                if !found_term {
                    return None;
                }
            }
            0x01 | 0x03 => pc += 3, // TX_RAM, TX_MOVE
            0x02 | 0x09 => pc += 4, // TX_BCD, TX_NUM
            0x17 => {
                // TX_FAR: 17 lo hi bank (verify bank < NUM_BANKS and ptr in ROM!)
                let ptr = rom_u16(rom, bank, pc + 1);
                let fb = rom_u8(rom, bank, pc + 3);
                if (fb as usize) >= NUM_BANKS || ptr >= 0x8000 {
                    return None;
                }
                pc += 4;
            }
            0x04 => pc += 5, // TX_BOX
            0x0C => pc += 2, // TX_DOTS (count)
            0x05..=0x07 | 0x0A | 0x0B | 0x0D..=0x16 => pc += 1, // 1-byte text commands
            _ => return None,
        }
    }
    None
}

// Check if a target address looks like valid SM83 code (heuristic for jump table length detection).
fn looks_like_code(rom: &[u8], bank: u8, pc: u16) -> bool {
    if pc < 0x0040 || pc >= 0x8000 {
        return false;
    }
    if bank == 0 && pc >= 0x4000 {
        return false;
    }
    if bank != 0 && pc < 0x4000 {
        // Jump tables in ROMX can validly point to Bank 0 functions!
        return looks_like_code(rom, 0, pc);
    }
    // Check first up to 12 instructions along linear path for invalid opcodes or obvious text/data
    let mut cur = pc;
    let mut steps = 0;
    while steps < 12 {
        let d = match decode(rom, bank, cur) {
            Some(d) => d,
            None => return false,
        };
        // Unlikely opcodes at very start of a function:
        if steps == 0 && matches!(d.op, 0x10 | 0x76 | 0xFF) {
            return false;
        }
        // Check branch targets don't go completely wild
        if matches!(d.op, 0xC3 | 0xCD | 0xC2 | 0xCA | 0xD2 | 0xDA | 0xC4 | 0xCC | 0xD4 | 0xDC) {
            let tgt = d.imm16();
            if tgt >= 0x8000 && tgt != 0xFF80 {
                return false;
            }
        }
        if d.is_unconditional_terminator() {
            return true;
        }
        cur = d.next_pc();
        steps += 1;
    }
    true
}

// Walk a 2-byte same-bank pointer table starting at `(bank, table_addr)` with safety bounds.
fn walk_jump_table(
    rom: &[u8],
    bank: u8,
    table_addr: u16,
    max_entries: usize,
    known_code: &BTreeSet<CodeAddr>,
) -> Vec<CodeAddr> {
    let mut out = Vec::new();
    let mut addr = table_addr;
    let mut min_target = u16::MAX;
    for idx in 0..max_entries {
        if addr >= 0x7FFE || (bank == 0 && addr >= 0x3FFE) {
            break;
        }
        // Stop if we hit a target address we already read from this table (table right before its handlers!)
        if idx > 0 && addr >= min_target {
            break;
        }
        // Stop if we hit already-discovered code (other than the first entry)
        if idx > 0 && known_code.contains(&CodeAddr::new(bank, addr)) {
            break;
        }
        let target = rom_u16(rom, bank, addr);
        if target == 0x0000 {
            // Allow `dw 0` unused slots inside jump tables (e.g. MoveEffectJumpTable in engine/battle/effects.asm)
            // if a valid code pointer follows within the next 2 slots!
            let mut has_more = false;
            for look in 1..=2u16 {
                let next_a = addr.wrapping_add(look * 2);
                if next_a < 0x7FFE && !(bank == 0 && next_a >= 0x3FFE) {
                    let nt = rom_u16(rom, bank, next_a);
                    let nb = if nt < 0x4000 { 0 } else { bank };
                    if nt >= 0x0150 && nt < 0x8000 && looks_like_code(rom, nb, nt) {
                        has_more = true;
                        break;
                    }
                }
            }
            if has_more {
                addr = addr.wrapping_add(2);
                continue;
            }
            break;
        }
        let tgt_bank = if target < 0x4000 { 0 } else { bank };
        if target < 0x0150 || target >= 0x8000 || !looks_like_code(rom, tgt_bank, target) {
            break;
        }
        if target > table_addr && target < min_target && tgt_bank == bank {
            min_target = target;
        }
        out.push(CodeAddr::new(tgt_bank, target));
        addr = addr.wrapping_add(2);
    }
    out
}

#[derive(Debug)]
struct Analysis {
    // Every discovered instruction start, mapped to its decoded instruction
    instrs: BTreeMap<CodeAddr, Decoded>,
    // Every address that is a basic block start (target of branch/call/table/vector/fallthrough-after-branch)
    block_starts: BTreeSet<CodeAddr>,
    // Track discovered jump tables to avoid re-scanning
    scanned_tables: BTreeSet<(u8, u16)>,
}

impl Analysis {
    fn new() -> Self {
        Self {
            instrs: BTreeMap::new(),
            block_starts: BTreeSet::new(),
            scanned_tables: BTreeSet::new(),
        }
    }
}

fn analyze_rom(rom: &[u8], syms: &KnownSyms) -> Analysis {
    let mut an = Analysis::new();
    let mut queue: VecDeque<(CodeAddr, Option<u8>)> = VecDeque::new();
    let mut enqueued: BTreeSet<(CodeAddr, Option<u8>)> = BTreeSet::new();
    let mut enqueued_addr: BTreeSet<CodeAddr> = BTreeSet::new();

    let enqueue = |addr: CodeAddr,
                   bank_ctx: Option<u8>,
                   queue: &mut VecDeque<(CodeAddr, Option<u8>)>,
                   enqueued: &mut BTreeSet<(CodeAddr, Option<u8>)>,
                   enqueued_addr: &mut BTreeSet<CodeAddr>,
                   block_starts: &mut BTreeSet<CodeAddr>| {
        if addr.pc >= 0x8000 || (addr.bank as usize) >= NUM_BANKS {
            return;
        }
        let canon = CodeAddr::new(addr.bank, addr.pc);
        let ctx = if canon.bank == 0 { bank_ctx } else { None };
        block_starts.insert(canon);
        enqueued_addr.insert(canon);
        if enqueued.insert((canon, ctx)) {
            queue.push_back((canon, ctx));
        }
    };

    // 1. Hardware interrupt & entry vectors
    for &pc in &[0x0040u16, 0x0048, 0x0050, 0x0058, 0x0060, 0x0100] {
        let init_ctx = if pc == 0x0100 { Some(1) } else { None };
        enqueue(CodeAddr::new(0, pc), init_ctx, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
    }

    // 2. PredefPointers (99 entries, 3 bytes each: bank, lo, hi)
    if syms.predef_pointers_addr != 0 {
        for idx in 0..99u16 {
            let entry = syms.predef_pointers_addr + idx * 3;
            let b = rom_u8(rom, syms.predef_pointers_bank, entry);
            let pc = rom_u16(rom, syms.predef_pointers_bank, entry + 1);
            if (b as usize) < NUM_BANKS && pc < 0x8000 {
                enqueue(CodeAddr::new(b, pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
            }
        }
    }

    // 3. TextCommandJumpTable (14 entries in Bank 0)
    if syms.text_cmd_jump_table != 0 {
        for idx in 0..14u16 {
            let pc = rom_u16(rom, 0, syms.text_cmd_jump_table + idx * 2);
            if pc < 0x4000 {
                enqueue(CodeAddr::new(0, pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
            }
        }
    }

    // 4. All 248 Map Headers -> MapScript + TextPointers (TX_ASM $08!)
    if syms.map_header_banks_addr != 0 && syms.map_header_ptrs_addr != 0 {
        let mut seen_headers: BTreeSet<(u8, u16)> = BTreeSet::new();
        let mut seen_text_ptrs: BTreeSet<(u8, u16)> = BTreeSet::new();
        for map_id in 0..248u16 {
            let map_bank = rom_u8(rom, syms.map_header_banks_bank, syms.map_header_banks_addr + map_id);
            let hdr_pc = rom_u16(rom, syms.map_header_ptrs_bank, syms.map_header_ptrs_addr + map_id * 2);
            if (map_bank as usize) >= NUM_BANKS || hdr_pc < 0x4000 || hdr_pc >= 0x7FF0 {
                continue;
            }
            if !seen_headers.insert((map_bank, hdr_pc)) {
                continue;
            }
            let text_ptrs = rom_u16(rom, map_bank, hdr_pc + 5);
            let script_ptr = rom_u16(rom, map_bank, hdr_pc + 7);
            if script_ptr >= 0x4000 && script_ptr < 0x8000 {
                enqueue(CodeAddr::new(map_bank, script_ptr), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
            }
            if text_ptrs >= 0x4000 && text_ptrs < 0x7FFE && seen_text_ptrs.insert((map_bank, text_ptrs)) {
                let mut min_txt = u16::MAX;
                for t_idx in 0..64u16 {
                    let entry_pc = text_ptrs + t_idx * 2;
                    if entry_pc >= 0x7FFE || (t_idx > 0 && entry_pc >= min_txt) {
                        break;
                    }
                    let txt_pc = rom_u16(rom, map_bank, entry_pc);
                    if txt_pc < 0x4000 || txt_pc >= 0x7FFF {
                        break;
                    }
                    let first = rom_u8(rom, map_bank, txt_pc);
                    if !matches!(first, 0x00..=0x0E | 0x17 | 0x50 | 0xF5..=0xFF) {
                        break;
                    }
                    if txt_pc > text_ptrs && txt_pc < min_txt {
                        min_txt = txt_pc;
                    }
                    if let Some(asm_pc) = scan_text_script_for_asm(rom, map_bank, txt_pc) {
                        enqueue(
                            CodeAddr::new(map_bank, asm_pc),
                            None,
                            &mut queue,
                            &mut enqueued,
                            &mut enqueued_addr,
                            &mut an.block_starts,
                        );
                    }
                }
            }
        }
    }

    // 5. TextPredefs in Bank 0 -> check for TX_ASM ($08)
    if syms.text_predefs_addr != 0 {
        for idx in 0..64u16 {
            let entry_pc = syms.text_predefs_addr + idx * 2;
            if entry_pc >= 0x3FFE {
                break;
            }
            let txt_pc = rom_u16(rom, 0, entry_pc);
            if txt_pc < 0x0150 || txt_pc >= 0x3FFF {
                break;
            }
            if let Some(asm_pc) = scan_text_script_for_asm(rom, 0, txt_pc) {
                enqueue(CodeAddr::new(0, asm_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
            }
        }
    }

    // 6. HiddenEventMaps -> all hidden event functions (dba)
    if syms.hidden_event_maps_bank != 0 {
        let b = syms.hidden_event_maps_bank;
        let mut p = syms.hidden_event_maps_addr;
        for _ in 0..120 {
            let map_id = rom_u8(rom, b, p);
            if map_id == 0xFF {
                break;
            }
            let list_ptr = rom_u16(rom, b, p + 1);
            p += 3;
            if list_ptr < 0x4000 || list_ptr >= 0x7FFA {
                continue;
            }
            let mut ep = list_ptr;
            for _ in 0..64 {
                let y = rom_u8(rom, b, ep);
                if y == 0xFF {
                    break;
                }
                let fn_bank = rom_u8(rom, b, ep + 3);
                let fn_pc = rom_u16(rom, b, ep + 4);
                if (fn_bank as usize) < NUM_BANKS && fn_pc < 0x8000 {
                    enqueue(CodeAddr::new(fn_bank, fn_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                }
                ep += 6;
            }
        }
    }

    // 7. Audio1/2/3/4 PlaySound entry points (banks 0x02, 0x08, 0x1F, 0x20)
    for &(ab, apc) in &syms.audio_play_targets {
        enqueue(CodeAddr::new(ab, apc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
    }

    // 8. NPCMovementScriptPointerTables (3 tables: PalletTown=map 0, PewterCity=map 2 x2)
    if syms.npc_move_tables_addr != 0 && syms.map_header_banks_addr != 0 {
        let pallet_bank = rom_u8(rom, syms.map_header_banks_bank, syms.map_header_banks_addr + 0);
        let pewter_bank = rom_u8(rom, syms.map_header_banks_bank, syms.map_header_banks_addr + 2);
        let npc_banks = [pallet_bank, pewter_bank, pewter_bank];
        for (idx, &nb) in npc_banks.iter().enumerate() {
            let tbl = rom_u16(rom, 0, syms.npc_move_tables_addr + (idx as u16) * 2);
            if tbl >= 0x4000 && tbl < 0x7FFE {
                for t in walk_jump_table(rom, nb, tbl, 32, &an.block_starts) {
                    enqueue(t, None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                }
            }
        }
    }

    // Fixed-point recursive descent + cross-block Bank 0 context propagation + jump table discovery!
    let mut pending_tables: Vec<(u8, u16, usize)> = Vec::new();
    let mut discovered_hl_targets: Vec<CodeAddr> = Vec::new();
    let mut visited_step: BTreeSet<(CodeAddr, Option<u8>)> = BTreeSet::new();

    loop {
        while let Some((start, init_bank_ctx)) = queue.pop_front() {
            let mut cur = start;
            let mut last_a: Option<u8> = None;
            let mut last_b: Option<u8> = None;
            let mut last_hl: Option<u16> = None;
            let mut last_de: Option<u16> = None;
            let mut last_bc: Option<u16> = None;
            let mut switched_bank: Option<u8> = init_bank_ctx;
            let mut saw_table_add = false;

            loop {
                let ctx_key = if cur.bank == 0 { switched_bank } else { None };
                if !visited_step.insert((cur, ctx_key)) {
                    break;
                }
                let d = match decode(rom, cur.bank, cur.pc) {
                    Some(d) => d,
                    None => break,
                };
                an.instrs.insert(cur, d);

                // Track constant loads
                match d.op {
                    0x3E => last_a = Some(d.b1),
                    0xAF => last_a = Some(0), // xor a
                    0x06 => last_b = Some(d.b1),
                    0x21 => {
                        last_hl = Some(d.imm16());
                        saw_table_add = false;
                    }
                    0x11 => last_de = Some(d.imm16()),
                    0x01 => last_bc = Some(d.imm16()),
                    0x19 | 0x09 => {
                        if last_hl.is_some() {
                            saw_table_add = true;
                        }
                    }
                    0xEA => {
                        let a16 = d.imm16();
                        if (0x2000..0x3000).contains(&a16) {
                            switched_bank = last_a;
                        }
                    }
                    0xD5 | 0xC5 => {
                        let pushed = if d.op == 0xD5 { last_de } else { last_bc };
                        if let Some(ret_val) = pushed {
                            let tb = if ret_val < 0x4000 { 0 } else { cur.bank };
                            if ret_val >= 0x0150 && ret_val < 0x8000 && looks_like_code(rom, tb, ret_val) {
                                let mut has_jphl = false;
                                for k in 0..8u16 {
                                    if rom_u8(rom, cur.bank, d.next_pc().wrapping_add(k)) == 0xE9 {
                                        has_jphl = true;
                                        break;
                                    }
                                }
                                if has_jphl {
                                    enqueue(
                                        CodeAddr::new(tb, ret_val),
                                        if tb == 0 { switched_bank } else { None },
                                        &mut queue,
                                        &mut enqueued,
                                        &mut enqueued_addr,
                                        &mut an.block_starts,
                                    );
                                }
                            }
                        }
                    }
                    _ => {}
                }

                // Resolve control flow & cross-bank patterns
                match d.op {
                    // Unconditional JR
                    0x18 => {
                        let tgt = CodeAddr::new(cur.bank, d.rel_target());
                        enqueue(tgt, switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        break;
                    }
                    // Conditional JR
                    0x20 | 0x28 | 0x30 | 0x38 => {
                        let tgt = CodeAddr::new(cur.bank, d.rel_target());
                        let fall = CodeAddr::new(cur.bank, d.next_pc());
                        enqueue(tgt, switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        enqueue(fall, switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        break;
                    }
                    // Unconditional / Conditional JP a16
                    0xC3 | 0xC2 | 0xCA | 0xD2 | 0xDA => {
                        let tgt_pc = d.imm16();
                        if tgt_pc == syms.bankswitch {
                            if let (Some(b), Some(hl)) = (last_b, last_hl) {
                                enqueue(CodeAddr::new(b, hl), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                            }
                        } else if tgt_pc == syms.call_func_in_table {
                            if let Some(hl) = last_hl {
                                let tb = if hl < 0x4000 { 0 } else { cur.bank };
                                pending_tables.push((tb, hl, 128));
                            }
                        } else if tgt_pc < 0x8000 {
                            let tb = if tgt_pc < 0x4000 {
                                0
                            } else if cur.bank == 0 {
                                switched_bank.unwrap_or(1)
                            } else {
                                cur.bank
                            };
                            if (tb as usize) < NUM_BANKS {
                                enqueue(
                                    CodeAddr::new(tb, tgt_pc),
                                    if tb == 0 { switched_bank } else { None },
                                    &mut queue,
                                    &mut enqueued,
                                    &mut enqueued_addr,
                                    &mut an.block_starts,
                                );
                            }
                        }
                        if d.op != 0xC3 {
                            enqueue(CodeAddr::new(cur.bank, d.next_pc()), switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        }
                        break;
                    }
                    // CALL / Conditional CALL a16
                    0xCD | 0xC4 | 0xCC | 0xD4 | 0xDC => {
                        let tgt_pc = d.imm16();
                        if tgt_pc == syms.bankswitch_common || tgt_pc == syms.bankswitch_home {
                            switched_bank = last_a;
                            enqueue(CodeAddr::new(0, tgt_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        } else if tgt_pc == syms.bankswitch {
                            enqueue(CodeAddr::new(0, tgt_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                            if let (Some(b), Some(hl)) = (last_b, last_hl) {
                                enqueue(CodeAddr::new(b, hl), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                            }
                        } else if tgt_pc == syms.call_func_in_table {
                            enqueue(CodeAddr::new(0, tgt_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                            if let Some(hl) = last_hl {
                                let tb = if hl < 0x4000 { 0 } else { cur.bank };
                                pending_tables.push((tb, hl, 128));
                            }
                        } else if tgt_pc == syms.jump_to_address {
                            enqueue(CodeAddr::new(0, tgt_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                            if let Some(hl) = last_hl {
                                let tb = if hl < 0x4000 { 0 } else { cur.bank };
                                if saw_table_add {
                                    pending_tables.push((tb, hl, 128));
                                } else if hl < 0x8000 {
                                    discovered_hl_targets.push(CodeAddr::new(tb, hl));
                                }
                            }
                        } else if tgt_pc < 0x8000 {
                            let tb = if tgt_pc < 0x4000 {
                                0
                            } else if cur.bank == 0 {
                                switched_bank.unwrap_or(1)
                            } else {
                                cur.bank
                            };
                            if (tb as usize) < NUM_BANKS {
                                enqueue(
                                    CodeAddr::new(tb, tgt_pc),
                                    if tb == 0 { switched_bank } else { None },
                                    &mut queue,
                                    &mut enqueued,
                                    &mut enqueued_addr,
                                    &mut an.block_starts,
                                );
                            }
                        }
                        // Fallthrough after CALL preserves switched_bank in Bank 0!
                        enqueue(CodeAddr::new(cur.bank, d.next_pc()), switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        if tgt_pc == syms.bankswitch_common || tgt_pc == syms.bankswitch_home {
                            cur = CodeAddr::new(cur.bank, d.next_pc());
                            continue;
                        }
                        break;
                    }
                    // JP HL
                    0xE9 => {
                        if let Some(hl) = last_hl {
                            let tb = if hl < 0x4000 { 0 } else { cur.bank };
                            if saw_table_add {
                                pending_tables.push((tb, hl, 256));
                            } else if hl < 0x8000 {
                                discovered_hl_targets.push(CodeAddr::new(tb, hl));
                            }
                        }
                        break;
                    }
                    // RET / RETI
                    0xC9 | 0xD9 => break,
                    // Conditional RET
                    0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                        enqueue(CodeAddr::new(cur.bank, d.next_pc()), switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        break;
                    }
                    // RST
                    0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                        let rst_pc = (d.op - 0xC7) as u16;
                        enqueue(CodeAddr::new(0, rst_pc), None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        enqueue(CodeAddr::new(cur.bank, d.next_pc()), switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        break;
                    }
                    // HALT / STOP -> continue at next_pc
                    0x76 | 0x10 => {
                        enqueue(CodeAddr::new(cur.bank, d.next_pc()), switched_bank, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
                        break;
                    }
                    _ => {
                        cur = CodeAddr::new(cur.bank, d.next_pc());
                    }
                }
            }
        }

        // Process any newly discovered jump tables & HL targets
        let mut added = 0usize;
        let tables = std::mem::take(&mut pending_tables);
        for (tb, taddr, max_e) in tables {
            if !an.scanned_tables.insert((tb, taddr)) {
                continue;
            }
            let targets = walk_jump_table(rom, tb, taddr, max_e, &an.block_starts);
            for t in targets {
                if !enqueued_addr.contains(&t) {
                    added += 1;
                }
                enqueue(t, None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
            }
        }
        let hl_tgts = std::mem::take(&mut discovered_hl_targets);
        for t in hl_tgts {
            if !enqueued_addr.contains(&t) && looks_like_code(rom, t.bank, t.pc) {
                added += 1;
                enqueue(t, None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
            }
        }

        // Second-order pattern: find ALL `farcall`/`callfar`/`farjp`/`jpfar` across already-discovered code
        // even when `ld b, BANK` and `ld hl, ADDR` were split across a branch or separated by other instrs,
        // PLUS local Bankswitch trampolines (`ld b, BANK; jp/call Bankswitch`, e.g. CallBattleCore)!
        let mut bank_trampolines: BTreeMap<(u8, u16), u8> = BTreeMap::new();
        for (&addr, &d) in &an.instrs {
            if d.op == 0x06 && (d.b1 as usize) < NUM_BANKS {
                if let Some(next_i) = an.instrs.get(&CodeAddr::new(addr.bank, d.next_pc())) {
                    if (next_i.op == 0xC3 || next_i.op == 0xCD) && next_i.imm16() == syms.bankswitch {
                        bank_trampolines.insert((addr.bank, addr.pc), d.b1);
                    }
                }
            }
        }
        let mut extra_far: Vec<CodeAddr> = Vec::new();
        for (&addr, &d) in &an.instrs {
            if (d.op == 0xCD || d.op == 0xC3) && d.imm16() != syms.bankswitch {
                let tgt_pc = d.imm16();
                let tgt_bank = if tgt_pc < 0x4000 { 0 } else { addr.bank };
                if let Some(&tramp_bank) = bank_trampolines.get(&(tgt_bank, tgt_pc)) {
                    let start_pc = addr.pc.saturating_sub(24);
                    let mut p = start_pc;
                    while p < addr.pc {
                        let ca = CodeAddr::new(addr.bank, p);
                        if let Some(prev) = an.instrs.get(&ca) {
                            if prev.op == 0x21 {
                                let hl = prev.imm16();
                                let hb = if hl < 0x4000 { 0 } else { tramp_bank };
                                if hl >= 0x0150 && hl < 0x8000 && looks_like_code(rom, hb, hl) {
                                    let tca = CodeAddr::new(hb, hl);
                                    if !enqueued_addr.contains(&tca) {
                                        extra_far.push(tca);
                                    }
                                }
                            }
                            p = prev.next_pc();
                        } else {
                            p += 1;
                        }
                    }
                }
            }
            if (d.op == 0xCD || d.op == 0xC3) && d.imm16() == syms.bankswitch {
                // Scan backwards up to 28 bytes in ROM for ALL `ld b, imm` (06 xx) and `ld hl, imm16` (21 lo hi)
                // (handles multi-branch Bankswitch merges like home/overworld.asm `00:0744 -> 03:4148`!)
                let start_pc = addr.pc.saturating_sub(28);
                let mut found_bs: Vec<u8> = Vec::new();
                let mut found_hls: Vec<u16> = Vec::new();
                let mut p = start_pc;
                while p < addr.pc {
                    let ca = CodeAddr::new(addr.bank, p);
                    if let Some(prev) = an.instrs.get(&ca) {
                        if prev.op == 0x06 {
                            if !found_bs.contains(&prev.b1) {
                                found_bs.push(prev.b1);
                            }
                        } else if prev.op == 0x21 {
                            let v = prev.imm16();
                            if !found_hls.contains(&v) {
                                found_hls.push(v);
                            }
                        }
                        p = prev.next_pc();
                    } else {
                        p += 1;
                    }
                }
                // Always pair the last `ld b` (and any other `ld b` if <= 2) with all nearby `ld hl`
                let bs_to_use: Vec<u8> = if found_bs.len() <= 2 {
                    found_bs
                } else {
                    vec![*found_bs.last().unwrap()]
                };
                for b in bs_to_use {
                    for &hl in &found_hls {
                        if (b as usize) < NUM_BANKS
                            && hl >= 0x0150
                            && hl < 0x8000
                            && looks_like_code(rom, if hl < 0x4000 { 0 } else { b }, hl)
                        {
                            let ca = CodeAddr::new(b, hl);
                            if !enqueued_addr.contains(&ca) {
                                extra_far.push(ca);
                            }
                        }
                    }
                }
            }
            // Also check `ld hl, NextText; ret/ret cc` (chained `TX_ASM` returning a text pointer in HL,
            // e.g. engine/battle/used_move_text.asm, common_text.asm, experience.asm, effects.asm!)
            if d.op == 0x21 {
                let next_ca = CodeAddr::new(addr.bank, d.next_pc());
                if let Some(next_i) = an.instrs.get(&next_ca) {
                    if matches!(next_i.op, 0xC9 | 0xC0 | 0xC8 | 0xD0 | 0xD8) {
                        let hl = d.imm16();
                        let tb = if hl < 0x4000 { 0 } else { addr.bank };
                        if let Some(asm_pc) = scan_text_script_for_asm(rom, tb, hl) {
                            let ca = CodeAddr::new(tb, asm_pc);
                            if !enqueued_addr.contains(&ca) {
                                extra_far.push(ca);
                            }
                        }
                    }
                }
            }
            // Also check `call/jp PrintText / PrintTextInternal / FarPrintText` for text scripts with `TX_ASM` ($08)!
            if (d.op == 0xCD || d.op == 0xC3)
                && (d.imm16() == syms.print_text
                    || d.imm16() == syms.print_text_internal
                    || d.imm16() == syms.far_print_text)
                && d.imm16() != 0
            {
                let is_far = d.imm16() == syms.far_print_text;
                let start_pc = addr.pc.saturating_sub(24);
                let mut found_bs: Vec<u8> = Vec::new();
                let mut found_hls: Vec<u16> = Vec::new();
                let mut p = start_pc;
                while p < addr.pc {
                    let ca = CodeAddr::new(addr.bank, p);
                    if let Some(prev) = an.instrs.get(&ca) {
                        if prev.op == 0x06 {
                            found_bs.push(prev.b1);
                        } else if prev.op == 0x21 {
                            found_hls.push(prev.imm16());
                        }
                        p = prev.next_pc();
                    } else {
                        p += 1;
                    }
                }
                for &hl in &found_hls {
                    if is_far {
                        for &b in &found_bs {
                            if (b as usize) < NUM_BANKS {
                                let tb = if hl < 0x4000 { 0 } else { b };
                                if let Some(asm_pc) = scan_text_script_for_asm(rom, tb, hl) {
                                    let ca = CodeAddr::new(tb, asm_pc);
                                    if !enqueued_addr.contains(&ca) {
                                        extra_far.push(ca);
                                    }
                                }
                            }
                        }
                    } else {
                        let tb = if hl < 0x4000 { 0 } else { addr.bank };
                        if let Some(asm_pc) = scan_text_script_for_asm(rom, tb, hl) {
                            let ca = CodeAddr::new(tb, asm_pc);
                            if !enqueued_addr.contains(&ca) {
                                extra_far.push(ca);
                            }
                        }
                    }
                }
            }
            // Also check `call/jp CallFunctionInTable` with `ld hl, table` up to 16 bytes earlier
            if (d.op == 0xCD || d.op == 0xC3) && d.imm16() == syms.call_func_in_table {
                let start_pc = addr.pc.saturating_sub(16);
                let mut found_hl: Option<u16> = None;
                let mut p = start_pc;
                while p < addr.pc {
                    let ca = CodeAddr::new(addr.bank, p);
                    if let Some(prev) = an.instrs.get(&ca) {
                        if prev.op == 0x21 {
                            found_hl = Some(prev.imm16());
                        }
                        p = prev.next_pc();
                    } else {
                        p += 1;
                    }
                }
                if let Some(hl) = found_hl {
                    let tb = if hl < 0x4000 { 0 } else { addr.bank };
                    if an.scanned_tables.insert((tb, hl)) {
                        for t in walk_jump_table(rom, tb, hl, 128, &an.block_starts) {
                            if !enqueued_addr.contains(&t) {
                                extra_far.push(t);
                            }
                        }
                    }
                }
            }
            // Also check `jp hl` with `ld hl/de/bc, table` up to 64 bytes earlier
            if d.op == 0xE9 {
                let start_pc = addr.pc.saturating_sub(64);
                let mut found_tables: Vec<u16> = Vec::new();
                let mut found_calls: Vec<u16> = Vec::new();
                let mut stride: usize = 2;
                let mut triple_add_count = 0usize;
                let mut triple_inc_de = 0usize;
                let mut triple_inc_hl = 0usize;
                let mut p = start_pc;
                while p < addr.pc {
                    let ca = CodeAddr::new(addr.bank, p);
                    if let Some(prev) = an.instrs.get(&ca) {
                        if prev.op == 0x09 || prev.op == 0x19 {
                            triple_add_count += 1;
                        }
                        if prev.op == 0x13 {
                            triple_inc_de += 1;
                        } else if prev.op == 0x23 {
                            triple_inc_hl += 1;
                        }
                        if prev.op == 0xCD && addr.pc.saturating_sub(p) <= 14 {
                            found_calls.push(prev.imm16());
                        }
                        if prev.op == 0x21 || prev.op == 0x11 || prev.op == 0x01 {
                            let v = prev.imm16();
                            if v == 3 || v == 4 || v == 9 {
                                stride = v as usize;
                            } else if v >= 0x0150 && v < 0x8000 {
                                found_tables.push(v);
                            }
                        }
                        p = prev.next_pc();
                    } else {
                        p += 1;
                    }
                }
                if (triple_add_count >= 3 || triple_inc_de >= 3 || triple_inc_hl >= 3) && stride == 2 {
                    stride = 3; // e.g. TrainerAIPointers (add hl,bc x3), SpecialEffectPointers (inc de x3)
                }
                // Check helper functions called right before `jp hl` (e.g. CheckPlayerStatusConditions,
                // CheckEnemyStatusConditions, GetMoveBoulderDustFunctionPointer):
                for callee_pc in found_calls {
                    let cb = if callee_pc < 0x4000 { 0 } else { addr.bank };
                    for off in 0..160u16 {
                        let q = callee_pc.wrapping_add(off);
                        if let Some(ci) = an.instrs.get(&CodeAddr::new(cb, q)) {
                            if ci.op == 0x21 {
                                let v = ci.imm16();
                                let vb = if v < 0x4000 { 0 } else { cb };
                                if v >= 0x0150 && v < 0x8000 {
                                    if looks_like_code(rom, vb, v) {
                                        let ca = CodeAddr::new(vb, v);
                                        if !enqueued_addr.contains(&ca) {
                                            extra_far.push(ca);
                                        }
                                    }
                                    if an.scanned_tables.insert((vb, v)) {
                                        for t in walk_jump_table(rom, vb, v, 16, &an.block_starts) {
                                            if !enqueued_addr.contains(&t) {
                                                extra_far.push(t);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if triple_add_count >= 3 && stride == 2 {
                    stride = 3; // e.g. TrainerAIPointers: add hl, bc x3
                }
                for tbl in found_tables {
                    let tb = if tbl < 0x4000 { 0 } else { addr.bank };
                    if !an.scanned_tables.insert((tb, tbl)) {
                        continue;
                    }
                    // Standard 2-byte pointer table
                    for t in walk_jump_table(rom, tb, tbl, 256, &an.block_starts) {
                        if !enqueued_addr.contains(&t) {
                            extra_far.push(t);
                        }
                    }
                    // Stride-4 table (`dw func, dw data`, e.g. SlotRewardPointers)
                    if stride == 4 {
                        let mut ep = tbl;
                        for _ in 0..16 {
                            if ep + 4 > 0x7FFF { break; }
                            let tgt = rom_u16(rom, tb, ep);
                            let tgt_b = if tgt < 0x4000 { 0 } else { tb };
                            if tgt >= 0x0150 && tgt < 0x8000 && looks_like_code(rom, tgt_b, tgt) {
                                let ca = CodeAddr::new(tgt_b, tgt);
                                if !enqueued_addr.contains(&ca) {
                                    extra_far.push(ca);
                                }
                            } else {
                                break;
                            }
                            ep += 4;
                        }
                    }
                    // Stride-3 table (`db id/count; dw func`, e.g. AnimationIdSpecialEffects, TrainerAIPointers, SpecialEffectPointers)
                    if stride == 3 {
                        let mut ep = tbl;
                        for _ in 0..128 {
                            if ep + 3 > 0x7FFF { break; }
                            let id = rom_u8(rom, tb, ep);
                            if id == 0xFF && ep != tbl { break; }
                            let tgt = rom_u16(rom, tb, ep + 1);
                            let tgt_b = if tgt < 0x4000 { 0 } else { tb };
                            if tgt >= 0x0150 && tgt < 0x8000 && looks_like_code(rom, tgt_b, tgt) {
                                let ca = CodeAddr::new(tgt_b, tgt);
                                if !enqueued_addr.contains(&ca) {
                                    extra_far.push(ca);
                                }
                            } else if ep != tbl {
                                break;
                            }
                            ep += 3;
                        }
                    }
                    // Stride-9 table (`TextBoxTextAndCoordTable`, func ptr at offset +7, terminated by $FF)
                    if stride == 9 {
                        let mut ep = tbl;
                        for _ in 0..64 {
                            if ep + 9 > 0x7FFF { break; }
                            let id = rom_u8(rom, tb, ep);
                            if id == 0xFF { break; }
                            let tgt = rom_u16(rom, tb, ep + 7);
                            let tgt_b = if tgt < 0x4000 { 0 } else { tb };
                            if tgt >= 0x0150 && tgt < 0x8000 && looks_like_code(rom, tgt_b, tgt) {
                                let ca = CodeAddr::new(tgt_b, tgt);
                                if !enqueued_addr.contains(&ca) {
                                    extra_far.push(ca);
                                }
                            }
                            ep += 9;
                        }
                    }
                }
            }
            // Detect split low/high pointer writes to WRAM (e.g. wAnimatedObjectJumptablePointer):
            // `ld a, LO` (3E lo); `ld [wAddr], a` (EA x y); `ld a, HI` (3E hi); `ld [wAddr+1], a` (EA x+1 y)
            if d.op == 0x3E {
                let p1 = d.next_pc();
                if let (Some(i1), Some(i2), Some(i3)) = (
                    an.instrs.get(&CodeAddr::new(addr.bank, p1)),
                    an.instrs.get(&CodeAddr::new(addr.bank, p1.wrapping_add(3))),
                    an.instrs.get(&CodeAddr::new(addr.bank, p1.wrapping_add(5))),
                ) {
                    if i1.op == 0xEA
                        && i2.op == 0x3E
                        && i3.op == 0xEA
                        && i3.imm16() == i1.imm16().wrapping_add(1)
                    {
                        let tbl = (d.b1 as u16) | ((i2.b1 as u16) << 8);
                        if tbl >= 0x4000 && tbl < 0x7FFE && addr.bank != 0 {
                            if an.scanned_tables.insert((addr.bank, tbl)) {
                                for t in walk_jump_table(rom, addr.bank, tbl, 128, &an.block_starts) {
                                    if !enqueued_addr.contains(&t) {
                                        extra_far.push(t);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // Detect local JumpTable / CallWithTurnFlipped helpers:
            // Any `call tgt` where tgt starts a tiny routine containing `jp hl` within 24 bytes!
            if d.op == 0xCD && d.imm16() >= 0x4000 && d.imm16() < 0x8000 {
                let tgt = d.imm16();
                let mut has_jphl = false;
                let mut has_add = false;
                for off in 0..24u16 {
                    let b = rom_u8(rom, addr.bank, tgt.wrapping_add(off));
                    if b == 0x19 || b == 0x09 { has_add = true; }
                    if b == 0xE9 { has_jphl = true; break; }
                    if b == 0xC9 { break; }
                }
                if has_jphl {
                    let start_pc = addr.pc.saturating_sub(16);
                    let mut found_hl: Option<u16> = None;
                    let mut p = start_pc;
                    while p < addr.pc {
                        if let Some(prev) = an.instrs.get(&CodeAddr::new(addr.bank, p)) {
                            if prev.op == 0x21 { found_hl = Some(prev.imm16()); }
                            p = prev.next_pc();
                        } else {
                            p += 1;
                        }
                    }
                    if let Some(hl) = found_hl {
                        let tb = if hl < 0x4000 { 0 } else { addr.bank };
                        if has_add {
                            if an.scanned_tables.insert((tb, hl)) {
                                for t in walk_jump_table(rom, tb, hl, 128, &an.block_starts) {
                                    if !enqueued_addr.contains(&t) { extra_far.push(t); }
                                }
                            }
                        } else if hl >= 0x0150 && hl < 0x8000 && looks_like_code(rom, tb, hl) {
                            let ca = CodeAddr::new(tb, hl);
                            if !enqueued_addr.contains(&ca) { extra_far.push(ca); }
                        }
                    }
                }
            }
            // Detect `ld de, 3` right after `ld hl, TABLE` (e.g. SpecialEffectPointers in animations.asm!)
            if d.op == 0x21 && d.imm16() >= 0x4000 && d.imm16() < 0x7FF0 {
                let tbl = d.imm16();
                if let Some(next_i) = an.instrs.get(&CodeAddr::new(addr.bank, d.next_pc())) {
                    if next_i.op == 0x11 && next_i.imm16() == 3 {
                        // Stride-3 table (`db key; dw ptr`, terminated by $FF)
                        if an.scanned_tables.insert((addr.bank, tbl)) {
                            let mut ep = tbl;
                            for _ in 0..128 {
                                if ep + 3 > 0x7FFF { break; }
                                if rom_u8(rom, addr.bank, ep) == 0xFF { break; }
                                let tgt = rom_u16(rom, addr.bank, ep + 1);
                                let tgt_b = if tgt < 0x4000 { 0 } else { addr.bank };
                                if tgt >= 0x0150 && tgt < 0x8000 && looks_like_code(rom, tgt_b, tgt) {
                                    let ca = CodeAddr::new(tgt_b, tgt);
                                    if !enqueued_addr.contains(&ca) { extra_far.push(ca); }
                                }
                                ep += 3;
                            }
                        }
                    }
                }
            }
        }
        for ca in extra_far {
            added += 1;
            enqueue(ca, None, &mut queue, &mut enqueued, &mut enqueued_addr, &mut an.block_starts);
        }

        if added == 0 && queue.is_empty() {
            break;
        }
    }

    an
}

// ============================================================================
// Rust Code Emitter (100% GamePKG scanner-clean, zero unsafe/macros/traits)
// ============================================================================

fn emit_reg_read(r: u8) -> &'static str {
    match r {
        0 => "g.b",
        1 => "g.c",
        2 => "g.d",
        3 => "g.e",
        4 => "g.h",
        5 => "g.l",
        6 => "g.read8(g.hl())",
        7 => "g.a",
        _ => "0",
    }
}

fn emit_reg_write(r: u8, val: &str) -> String {
    match r {
        0 => format!("g.b = {};", val),
        1 => format!("g.c = {};", val),
        2 => format!("g.d = {};", val),
        3 => format!("g.e = {};", val),
        4 => format!("g.h = {};", val),
        5 => format!("g.l = {};", val),
        6 => format!("g.write8(g.hl(), {});", val),
        7 => format!("g.a = {};", val),
        _ => String::new(),
    }
}

fn emit_cond(cc: u8) -> &'static str {
    match cc {
        0 => "!g.flag_z()",
        1 => "g.flag_z()",
        2 => "!g.flag_c()",
        3 => "g.flag_c()",
        _ => "false",
    }
}

fn emit_cb_instr(cb: u8, out: &mut String) {
    let reg = cb & 7;
    let op_group = cb >> 6;
    let sub = (cb >> 3) & 7;
    // CB instruction fetch takes 8 T-cycles (0xCB + opcode); memory (HL) adds 4 for read + 4 for write (except BIT which only reads).
    out.push_str("                g.tick(8);\n");
    match op_group {
        0 => {
            let helper = match sub {
                0 => "cb_rlc",
                1 => "cb_rrc",
                2 => "cb_rl",
                3 => "cb_rr",
                4 => "cb_sla",
                5 => "cb_sra",
                6 => "cb_swap",
                _ => "cb_srl",
            };
            if reg == 6 {
                out.push_str(&format!(
                    "                let v_t = g.read8(g.hl()); let v_r = g.{}(v_t); g.write8(g.hl(), v_r);\n",
                    helper
                ));
            } else {
                let rd = emit_reg_read(reg);
                let wr = emit_reg_write(reg, "v_r");
                out.push_str(&format!(
                    "                let v_r = g.{}({}); {}\n",
                    helper, rd, wr
                ));
            }
        }
        1 => {
            // BIT b, r
            let rd = emit_reg_read(reg);
            out.push_str(&format!("                let v_t = {}; g.cb_bit({}, v_t);\n", rd, sub));
        }
        2 => {
            // RES b, r
            let mask = !(1u8 << sub);
            if reg == 6 {
                out.push_str(&format!(
                    "                let v_t = g.read8(g.hl()) & 0x{:02X}; g.write8(g.hl(), v_t);\n",
                    mask
                ));
            } else {
                let rd = emit_reg_read(reg);
                let wr = emit_reg_write(reg, &format!("{} & 0x{:02X}", rd, mask));
                out.push_str(&format!("                {}\n", wr));
            }
        }
        _ => {
            // SET b, r
            let mask = 1u8 << sub;
            if reg == 6 {
                out.push_str(&format!(
                    "                let v_t = g.read8(g.hl()) | 0x{:02X}; g.write8(g.hl(), v_t);\n",
                    mask
                ));
            } else {
                let rd = emit_reg_read(reg);
                let wr = emit_reg_write(reg, &format!("{} | 0x{:02X}", rd, mask));
                out.push_str(&format!("                {}\n", wr));
            }
        }
    }
}

fn emit_instr(
    d: Decoded,
    bank: u8,
    fn_blocks: &BTreeSet<u16>,
    out: &mut String,
) -> bool {
    let op = d.op;
    let next = d.next_pc();
    let mut terminated = false;

    // Helper closure for jumping to a target PC in same bank vs cross-function
    let emit_jump_to = |tgt_pc: u16, out: &mut String| {
        out.push_str(&format!("                g.pc = 0x{:04X};\n", tgt_pc));
        if (tgt_pc < 0x4000) == (bank == 0) && fn_blocks.contains(&tgt_pc) {
            out.push_str("                if g.should_yield() { return; }\n");
            out.push_str("                continue;\n");
        } else {
            out.push_str("                return;\n");
        }
    };

    match op {
        // NOP
        0x00 => {
            out.push_str("                g.tick(4);\n");
        }
        // LD rr, d16
        0x01 => {
            out.push_str(&format!(
                "                g.tick(12); g.set_bc(0x{:04X});\n",
                d.imm16()
            ));
        }
        0x11 => {
            out.push_str(&format!(
                "                g.tick(12); g.set_de(0x{:04X});\n",
                d.imm16()
            ));
        }
        0x21 => {
            out.push_str(&format!(
                "                g.tick(12); g.set_hl(0x{:04X});\n",
                d.imm16()
            ));
        }
        0x31 => {
            out.push_str(&format!(
                "                g.tick(12); g.sp = 0x{:04X};\n",
                d.imm16()
            ));
        }
        // LD (rr), A
        0x02 => {
            out.push_str("                g.tick(4); g.write8(g.bc(), g.a);\n");
        }
        0x12 => {
            out.push_str("                g.tick(4); g.write8(g.de(), g.a);\n");
        }
        0x22 => {
            out.push_str("                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_add(1));\n");
        }
        0x32 => {
            out.push_str("                g.tick(4); let v_hl = g.hl(); g.write8(v_hl, g.a); g.set_hl(v_hl.wrapping_sub(1));\n");
        }
        // LD A, (rr)
        0x0A => {
            out.push_str("                g.tick(4); g.a = g.read8(g.bc());\n");
        }
        0x1A => {
            out.push_str("                g.tick(4); g.a = g.read8(g.de());\n");
        }
        0x2A => {
            out.push_str("                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_add(1));\n");
        }
        0x3A => {
            out.push_str("                g.tick(4); let v_hl = g.hl(); g.a = g.read8(v_hl); g.set_hl(v_hl.wrapping_sub(1));\n");
        }
        // INC rr
        0x03 => out.push_str("                g.tick(8); g.set_bc(g.bc().wrapping_add(1));\n"),
        0x13 => out.push_str("                g.tick(8); g.set_de(g.de().wrapping_add(1));\n"),
        0x23 => out.push_str("                g.tick(8); g.set_hl(g.hl().wrapping_add(1));\n"),
        0x33 => out.push_str("                g.tick(8); g.sp = g.sp.wrapping_add(1);\n"),
        // DEC rr
        0x0B => out.push_str("                g.tick(8); g.set_bc(g.bc().wrapping_sub(1));\n"),
        0x1B => out.push_str("                g.tick(8); g.set_de(g.de().wrapping_sub(1));\n"),
        0x2B => out.push_str("                g.tick(8); g.set_hl(g.hl().wrapping_sub(1));\n"),
        0x3B => out.push_str("                g.tick(8); g.sp = g.sp.wrapping_sub(1);\n"),
        // INC r
        0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x3C => {
            let r = (op >> 3) & 7;
            if r == 6 {
                out.push_str("                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_inc(v_t); g.write8(g.hl(), v_r);\n");
            } else {
                let rd = emit_reg_read(r);
                let wr = emit_reg_write(r, "v_r");
                out.push_str(&format!(
                    "                g.tick(4); let v_r = g.alu_inc({}); {}\n",
                    rd, wr
                ));
            }
        }
        // DEC r
        0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 | 0x3D => {
            let r = (op >> 3) & 7;
            if r == 6 {
                out.push_str("                g.tick(4); let v_t = g.read8(g.hl()); let v_r = g.alu_dec(v_t); g.write8(g.hl(), v_r);\n");
            } else {
                let rd = emit_reg_read(r);
                let wr = emit_reg_write(r, "v_r");
                out.push_str(&format!(
                    "                g.tick(4); let v_r = g.alu_dec({}); {}\n",
                    rd, wr
                ));
            }
        }
        // LD r, d8
        0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x36 | 0x3E => {
            let r = (op >> 3) & 7;
            let wr = emit_reg_write(r, &format!("0x{:02X}", d.b1));
            out.push_str(&format!("                g.tick(8); {}\n", wr));
        }
        // RLCA / RRCA / RLA / RRA
        0x07 => out.push_str("                g.tick(4); g.op_rlca();\n"),
        0x0F => out.push_str("                g.tick(4); g.op_rrca();\n"),
        0x17 => out.push_str("                g.tick(4); g.op_rla();\n"),
        0x1F => out.push_str("                g.tick(4); g.op_rra();\n"),
        // LD (a16), SP
        0x08 => {
            out.push_str(&format!(
                "                g.tick(12); g.write8(0x{:04X}, (g.sp & 0xFF) as u8); g.write8(0x{:04X}, (g.sp >> 8) as u8);\n",
                d.imm16(),
                d.imm16().wrapping_add(1)
            ));
        }
        // ADD HL, rr
        0x09 => out.push_str("                g.tick(8); g.alu_add_hl(g.bc());\n"),
        0x19 => out.push_str("                g.tick(8); g.alu_add_hl(g.de());\n"),
        0x29 => out.push_str("                g.tick(8); g.alu_add_hl(g.hl());\n"),
        0x39 => out.push_str("                g.tick(8); g.alu_add_hl(g.sp);\n"),
        // STOP
        0x10 => {
            out.push_str(&format!(
                "                g.tick(4); g.do_stop(); g.pc = 0x{:04X}; return;\n",
                next
            ));
            terminated = true;
        }
        // JR e8
        0x18 => {
            out.push_str("                g.tick(12);\n");
            emit_jump_to(d.rel_target(), out);
            terminated = true;
        }
        // JR cc, e8
        0x20 | 0x28 | 0x30 | 0x38 => {
            let cc = (op >> 3) & 3;
            let tgt = d.rel_target();
            out.push_str(&format!("                if {} {{\n", emit_cond(cc)));
            out.push_str("                    g.tick(12);\n");
            out.push_str(&format!("                    g.pc = 0x{:04X};\n", tgt));
            if (tgt < 0x4000) == (bank == 0) && fn_blocks.contains(&tgt) {
                out.push_str("                    if g.should_yield() { return; }\n");
                out.push_str("                    continue;\n");
            } else {
                out.push_str("                    return;\n");
            }
            out.push_str("                }\n");
            out.push_str("                g.tick(8);\n");
            emit_jump_to(next, out);
            terminated = true;
        }
        // DAA / CPL / SCF / CCF
        0x27 => out.push_str("                g.tick(4); g.op_daa();\n"),
        0x2F => out.push_str("                g.tick(4); g.a = !g.a; g.f = (g.f & 0x90) | 0x60;\n"),
        0x37 => out.push_str("                g.tick(4); g.f = (g.f & 0x80) | 0x10;\n"),
        0x3F => out.push_str("                g.tick(4); g.f = (g.f & 0x80) | ((g.f ^ 0x10) & 0x10);\n"),
        // HALT
        0x76 => {
            out.push_str(&format!(
                "                g.tick(4); g.pc = 0x{:04X}; g.do_halt(); return;\n",
                next
            ));
            terminated = true;
        }
        // LD r, r' (0x40..=0x7F except 0x76)
        0x40..=0x7F => {
            let dst = (op >> 3) & 7;
            let src = op & 7;
            if dst == src && dst != 6 {
                out.push_str("                g.tick(4);\n");
            } else {
                let rd = emit_reg_read(src);
                let wr = emit_reg_write(dst, "v_t");
                out.push_str(&format!("                g.tick(4); let v_t = {}; {}\n", rd, wr));
            }
        }
        // ALU A, r (0x80..=0xBF)
        0x80..=0xBF => {
            let alu = (op >> 3) & 7;
            let src = op & 7;
            let helper = match alu {
                0 => "alu_add",
                1 => "alu_adc",
                2 => "alu_sub",
                3 => "alu_sbc",
                4 => "alu_and",
                5 => "alu_xor",
                6 => "alu_or",
                _ => "alu_cp",
            };
            let rd = emit_reg_read(src);
            out.push_str(&format!("                g.tick(4); let v_t = {}; g.{}(v_t);\n", rd, helper));
        }
        // RET cc
        0xC0 | 0xC8 | 0xD0 | 0xD8 => {
            let cc = (op >> 3) & 3;
            out.push_str(&format!("                if {} {{\n", emit_cond(cc)));
            out.push_str("                    g.tick(12); g.pc = g.pop16(); return;\n");
            out.push_str("                }\n");
            out.push_str("                g.tick(8);\n");
            emit_jump_to(next, out);
            terminated = true;
        }
        // POP rr
        0xC1 => out.push_str("                g.tick(4); let v_w = g.pop16(); g.set_bc(v_w);\n"),
        0xD1 => out.push_str("                g.tick(4); let v_w = g.pop16(); g.set_de(v_w);\n"),
        0xE1 => out.push_str("                g.tick(4); let v_w = g.pop16(); g.set_hl(v_w);\n"),
        0xF1 => out.push_str("                g.tick(4); let v_w = g.pop16(); g.set_af(v_w);\n"),
        // PUSH rr
        0xC5 => out.push_str("                g.tick(8); g.push16(g.bc());\n"),
        0xD5 => out.push_str("                g.tick(8); g.push16(g.de());\n"),
        0xE5 => out.push_str("                g.tick(8); g.push16(g.hl());\n"),
        0xF5 => out.push_str("                g.tick(8); g.push16(g.af());\n"),
        // JP cc, a16
        0xC2 | 0xCA | 0xD2 | 0xDA => {
            let cc = (op >> 3) & 3;
            let tgt = d.imm16();
            out.push_str(&format!("                if {} {{\n", emit_cond(cc)));
            out.push_str("                    g.tick(16);\n");
            out.push_str(&format!("                    g.pc = 0x{:04X};\n", tgt));
            if (tgt < 0x4000) == (bank == 0) && fn_blocks.contains(&tgt) {
                out.push_str("                    if g.should_yield() { return; }\n");
                out.push_str("                    continue;\n");
            } else {
                out.push_str("                    return;\n");
            }
            out.push_str("                }\n");
            out.push_str("                g.tick(12);\n");
            emit_jump_to(next, out);
            terminated = true;
        }
        // JP a16
        0xC3 => {
            out.push_str("                g.tick(16);\n");
            emit_jump_to(d.imm16(), out);
            terminated = true;
        }
        // CALL cc, a16
        0xC4 | 0xCC | 0xD4 | 0xDC => {
            let cc = (op >> 3) & 3;
            let tgt = d.imm16();
            out.push_str(&format!("                if {} {{\n", emit_cond(cc)));
            out.push_str(&format!(
                "                    g.tick(16); g.push16(0x{:04X}); g.pc = 0x{:04X}; return;\n",
                next, tgt
            ));
            out.push_str("                }\n");
            out.push_str("                g.tick(12);\n");
            emit_jump_to(next, out);
            terminated = true;
        }
        // CALL a16
        0xCD => {
            out.push_str(&format!(
                "                g.tick(16); g.push16(0x{:04X}); g.pc = 0x{:04X}; return;\n",
                next,
                d.imm16()
            ));
            terminated = true;
        }
        // RET
        0xC9 => {
            out.push_str("                g.tick(8); g.pc = g.pop16(); return;\n");
            terminated = true;
        }
        // RETI
        0xD9 => {
            out.push_str("                g.tick(8); g.ime = true; g.ime_delay = 0; g.pc = g.pop16(); return;\n");
            terminated = true;
        }
        // ALU A, d8
        0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
            let alu = (op >> 3) & 7;
            let helper = match alu {
                0 => "alu_add",
                1 => "alu_adc",
                2 => "alu_sub",
                3 => "alu_sbc",
                4 => "alu_and",
                5 => "alu_xor",
                6 => "alu_or",
                _ => "alu_cp",
            };
            out.push_str(&format!("                g.tick(8); g.{}(0x{:02X});\n", helper, d.b1));
        }
        // RST
        0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
            let vec = (op - 0xC7) as u16;
            out.push_str(&format!(
                "                g.tick(8); g.push16(0x{:04X}); g.pc = 0x{:04X}; return;\n",
                next, vec
            ));
            terminated = true;
        }
        // CB prefix
        0xCB => {
            emit_cb_instr(d.b1, out);
        }
        // LDH (a8), A
        0xE0 => {
            out.push_str(&format!(
                "                g.tick(8); g.write8(0xFF{:02X}, g.a);\n",
                d.b1
            ));
        }
        // LDH A, (a8)
        0xF0 => {
            out.push_str(&format!(
                "                g.tick(8); g.a = g.read8(0xFF{:02X});\n",
                d.b1
            ));
        }
        // LD (C), A
        0xE2 => {
            out.push_str("                g.tick(4); g.write8(0xFF00 | (g.c as u16), g.a);\n");
        }
        // LD A, (C)
        0xF2 => {
            out.push_str("                g.tick(4); g.a = g.read8(0xFF00 | (g.c as u16));\n");
        }
        // ADD SP, e8
        0xE8 => {
            out.push_str(&format!(
                "                g.tick(16); g.sp = g.alu_add_sp(0x{:02X});\n",
                d.b1
            ));
        }
        // LD HL, SP+e8
        0xF8 => {
            out.push_str(&format!(
                "                g.tick(12); let v_w = g.alu_add_sp(0x{:02X}); g.set_hl(v_w);\n",
                d.b1
            ));
        }
        // JP HL
        0xE9 => {
            out.push_str("                g.tick(4); g.pc = g.hl(); return;\n");
            terminated = true;
        }
        // LD (a16), A
        0xEA => {
            out.push_str(&format!(
                "                g.tick(12); g.write8(0x{:04X}, g.a);\n",
                d.imm16()
            ));
        }
        // LD A, (a16)
        0xFA => {
            out.push_str(&format!(
                "                g.tick(12); g.a = g.read8(0x{:04X});\n",
                d.imm16()
            ));
        }
        // DI
        0xF3 => {
            out.push_str("                g.tick(4); g.ime = false; g.ime_delay = 0;\n");
        }
        // EI
        0xFB => {
            out.push_str("                g.tick(4); if !g.ime { g.ime_delay = 1; }\n");
        }
        // LD SP, HL
        0xF9 => {
            out.push_str("                g.tick(8); g.sp = g.hl();\n");
        }
        _ => {
            out.push_str("                g.tick(4);\n");
        }
    }

    // Step EI delay after each instruction (except EI itself which just set it to 2)
    if op != 0xFB && op != 0xF3 && op != 0xD9 {
        // Inline fast EI delay check only when non-terminated (terminated blocks check in top loop too,
        // wait: what about `ei; ret` or `ei; jp`? Handle before return!)
        // Handled via `g.step_ime()`? Wait: calling `g.step_ime()` on EVERY instruction would add bloat;
        // instead, `g.tick(n)` or `if g.ime_delay != 0` — wait! Even smarter:
        // Only the instruction IMMEDIATELY after `EI` needs to fire `ime_delay`, OR `g.step_ime()` inside `tick`?
        // WAIT: `g.tick()` is called ONCE per instruction! Putting `ime_delay` step inside `g.on_instr()` or emitting it ONLY after `EI`!
        // Let's handle `ime_delay` cleanly in `emit_block` right when an instruction follows `EI`, AND in `dispatch` on block exit!
    }

    terminated
}

// Emit one bank split into <= MAX_BLOCKS_PER_FILE sub-files so every .rs file stays
// well under GamePKG's per-file Rust token budget and compiles in parallel.
fn emit_bank_files(
    bank: u8,
    blocks: &BTreeMap<u16, Vec<Decoded>>,
    out_dir: &std::path::Path,
) -> Vec<String> {
    const CHUNK_BLOCKS: usize = 36;
    const FNS_PER_FILE: usize = 8; // <= 288 blocks (~25k tokens) per file!

    let block_pcs: Vec<u16> = blocks.keys().copied().collect();
    let chunks: Vec<&[u16]> = block_pcs.chunks(CHUNK_BLOCKS).collect();
    let mut part_mod_names: Vec<String> = Vec::new();
    let mut all_fn_ranges: Vec<(u16, u16, String)> = Vec::new();

    for (part_idx, fn_chunks) in chunks.chunks(FNS_PER_FILE).enumerate() {
        let part_mod = format!("b_{:02x}_{}", bank, part_idx);
        let mut out = String::with_capacity(fn_chunks.len() * CHUNK_BLOCKS * 240);
        out.push_str(&format!(
            "// Statically recompiled SM83 code for Pokemon Yellow ROM bank 0x{:02X} (part {}).\n",
            bank, part_idx
        ));
        out.push_str("// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.\n\n");
        out.push_str("use crate::gb::Gb;\n\n");

        for chunk in fn_chunks {
            let first_pc = chunk[0];
            let last_pc = *chunk.last().unwrap();
            let fn_name = format!("f_{:02x}_{:04x}", bank, first_pc);
            let fn_set: BTreeSet<u16> = chunk.iter().copied().collect();
            all_fn_ranges.push((
                first_pc,
                last_pc,
                format!("crate::recomp::{}::{}", part_mod, fn_name),
            ));

            out.push_str(&format!("pub fn {}(g: &mut Gb) {{\n", fn_name));
            out.push_str("    loop {\n");
            out.push_str("        match g.pc {\n");

            for &bpc in *chunk {
                let instrs = &blocks[&bpc];
                out.push_str(&format!("            0x{:04X} => {{\n", bpc));
                let mut terminated = false;
                let mut prev_was_ei = false;
                for &d in instrs {
                    let term = emit_instr(d, bank, &fn_set, &mut out);
                    if prev_was_ei && !term {
                        out.push_str(&format!(
                            "                g.pc = 0x{:04X}; if g.should_yield() {{ return; }}\n",
                            d.next_pc()
                        ));
                    }
                    prev_was_ei = d.op == 0xFB;
                    if term {
                        terminated = true;
                        break;
                    }
                }
                if !terminated {
                    let fall_pc = instrs.last().unwrap().next_pc();
                    out.push_str(&format!("                g.pc = 0x{:04X};\n", fall_pc));
                    if fn_set.contains(&fall_pc) {
                        out.push_str("                if g.should_yield() { return; }\n");
                    } else {
                        out.push_str("                return;\n");
                    }
                }
                out.push_str("            }\n");
            }

            out.push_str("            _ => { g.on_uncompiled(); return; }\n");
            out.push_str("        }\n");
            out.push_str("    }\n");
            out.push_str("}\n\n");
        }

        fs::write(out_dir.join(format!("{}.rs", part_mod)), out).expect("write bank part");
        part_mod_names.push(part_mod);
    }

    // Write tiny bank dispatcher module `bank_XX.rs`
    let mut disp = String::new();
    disp.push_str(&format!(
        "// Static PC dispatcher for Pokemon Yellow ROM bank 0x{:02X}.\n\n",
        bank
    ));
    disp.push_str("use crate::gb::Gb;\n\n");
    disp.push_str("pub fn dispatch(g: &mut Gb) {\n");
    disp.push_str("    let v_pc = g.pc;\n");
    emit_range_dispatch(&all_fn_ranges, 4, &mut disp);
    disp.push_str("}\n");
    fs::write(out_dir.join(format!("bank_{:02x}.rs", bank)), disp).expect("write bank dispatch");

    part_mod_names
}

fn emit_range_dispatch(ranges: &[(u16, u16, String)], indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    // Flat low-nesting-depth range dispatch (depth <= 2) to stay well within
    // GamePKG's AST expression complexity budget while still using coarse early skips.
    if ranges.len() <= 12 {
        for (lo, hi, name) in ranges {
            if *lo == 0 {
                out.push_str(&format!(
                    "{}if v_pc <= 0x{:04X} {{ {}(g); return; }}\n",
                    pad, hi, name
                ));
            } else {
                out.push_str(&format!(
                    "{}if v_pc >= 0x{:04X} && v_pc <= 0x{:04X} {{ {}(g); return; }}\n",
                    pad, lo, hi, name
                ));
            }
        }
        out.push_str(&format!("{}g.on_uncompiled();\n", pad));
        return;
    }
    // Coarse grouping into chunks of 8 ranges (nesting depth strictly 2!)
    for group in ranges.chunks(8) {
        let g_lo = group[0].0;
        let g_hi = group[group.len() - 1].1;
        if g_lo == 0 {
            out.push_str(&format!("{}if v_pc <= 0x{:04X} {{\n", pad, g_hi));
        } else {
            out.push_str(&format!(
                "{}if v_pc >= 0x{:04X} && v_pc <= 0x{:04X} {{\n",
                pad, g_lo, g_hi
            ));
        }
        for (lo, hi, name) in group {
            if *lo == 0 {
                out.push_str(&format!(
                    "{}    if v_pc <= 0x{:04X} {{ {}(g); return; }}\n",
                    pad, hi, name
                ));
            } else {
                out.push_str(&format!(
                    "{}    if v_pc >= 0x{:04X} && v_pc <= 0x{:04X} {{ {}(g); return; }}\n",
                    pad, lo, hi, name
                ));
            }
        }
        out.push_str(&format!("{}    g.on_uncompiled();\n{}    return;\n{}}}\n", pad, pad, pad));
    }
    out.push_str(&format!("{}g.on_uncompiled();\n", pad));
}

fn build_blocks_for_bank(an: &Analysis, bank: u8) -> BTreeMap<u16, Vec<Decoded>> {
    let mut blocks: BTreeMap<u16, Vec<Decoded>> = BTreeMap::new();
    let bank_starts: Vec<u16> = an
        .block_starts
        .iter()
        .filter(|a| a.bank == bank)
        .map(|a| a.pc)
        .collect();

    for &start_pc in &bank_starts {
        let mut cur = start_pc;
        let mut instrs = Vec::new();
        loop {
            let ca = CodeAddr::new(bank, cur);
            let d = match an.instrs.get(&ca) {
                Some(&d) => d,
                None => break,
            };
            instrs.push(d);
            if d.ends_block() {
                break;
            }
            let next = d.next_pc();
            if an.block_starts.contains(&CodeAddr::new(bank, next)) {
                break;
            }
            cur = next;
        }
        if !instrs.is_empty() {
            blocks.insert(start_pc, instrs);
        }
    }
    blocks
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rom_path = if args.len() >= 2 {
        PathBuf::from(&args[1])
    } else {
        PathBuf::from(r"C:\Users\User\Games\ROMs\Pokemon - Yellow Version (UE) [C][!].gbc")
    };
    let out_dir = if args.len() >= 3 {
        PathBuf::from(&args[2])
    } else {
        PathBuf::from(r"pokemon-yellow\source\src\recomp")
    };

    let rom = fs::read(&rom_path).expect("failed to read Pokemon Yellow ROM");
    assert_eq!(rom.len(), ROM_SIZE, "ROM must be exactly 1 MiB (Pokemon Yellow UE)");

    let syms = locate_known_syms(&rom);
    println!("Located symbols: {:X?}", syms);

    let an = analyze_rom(&rom, &syms);

    let mut total_instrs = 0usize;
    let mut total_bytes = 0usize;
    let mut total_blocks = 0usize;
    let mut active_banks: Vec<u8> = Vec::new();

    fs::create_dir_all(&out_dir).expect("failed to create recomp output dir");

    let mut all_part_mods: Vec<String> = Vec::new();
    // Clean previous generated files in out_dir
    if let Ok(entries) = fs::read_dir(&out_dir) {
        for e in entries.flatten() {
            let _ = fs::remove_file(e.path());
        }
    }

    for bank in 0..NUM_BANKS as u8 {
        let blocks = build_blocks_for_bank(&an, bank);
        if blocks.is_empty() {
            continue;
        }
        active_banks.push(bank);
        let b_instrs: usize = blocks.values().map(|v| v.len()).sum();
        let b_bytes: usize = blocks
            .values()
            .flat_map(|v| v.iter())
            .map(|d| d.len as usize)
            .sum();
        total_instrs += b_instrs;
        total_bytes += b_bytes;
        total_blocks += blocks.len();
        println!(
            "Bank 0x{:02X}: {:4} blocks, {:5} instrs, {:5} bytes",
            bank,
            blocks.len(),
            b_instrs,
            b_bytes
        );

        let parts = emit_bank_files(bank, &blocks, &out_dir);
        all_part_mods.extend(parts);
    }

    // Write ram_code.rs (hDMARoutine at $FF80)
    let ram_code = r#"// Statically compiled RAM routines for Pokemon Yellow.
// The only RAM code executed by Pokemon Yellow is `hDMARoutine` at $FF80 (OAM DMA).

use crate::gb::Gb;

pub fn dispatch_ram(g: &mut Gb) {
    if g.pc == 0xFF80 {
        // Exact hDMARoutine:
        //   ld a, HIGH(wShadowOAM) ($C3)
        //   ldh [rDMA], a          ($FF46)
        //   ld a, 40
        // .wait: dec a; jr nz, .wait
        //   ret
        g.tick(8);
        g.a = 0xC3;
        g.tick(8);
        g.write8(0xFF46, g.a);
        g.tick(8);
        // 40 iterations of (dec a [4] + jr nz [12]) - 4 on last = 636 T-cycles
        g.tick(636);
        g.a = 0;
        g.f = (g.f & 0x10) | 0xC0;
        g.tick(8);
        g.pc = g.pop16();
        return;
    }
    g.on_uncompiled();
}
"#;
    fs::write(out_dir.join("ram_code.rs"), ram_code).expect("write ram_code.rs");

    // Write dispatch.rs
    let mut disp = String::new();
    disp.push_str("// Top-level static bank dispatcher for Pokemon Yellow.\n");
    disp.push_str("// Zero opcode fetch/decode at runtime.\n\n");
    disp.push_str("use crate::gb::Gb;\n\n");
    disp.push_str("pub fn dispatch(g: &mut Gb) {\n");
    disp.push_str("    let v_pc = g.pc;\n");
    disp.push_str("    if v_pc < 0x4000 {\n");
    disp.push_str("        crate::recomp::bank_00::dispatch(g);\n");
    disp.push_str("    } else if v_pc < 0x8000 {\n");
    disp.push_str("        match g.effective_rom_bank() {\n");
    for &b in &active_banks {
        disp.push_str(&format!(
            "            0x{:02X} => crate::recomp::bank_{:02x}::dispatch(g),\n",
            b, b
        ));
    }
    disp.push_str("            _ => g.on_uncompiled(),\n");
    disp.push_str("        }\n");
    disp.push_str("    } else {\n");
    disp.push_str("        crate::recomp::ram_code::dispatch_ram(g);\n");
    disp.push_str("    }\n");
    disp.push_str("}\n");
    fs::write(out_dir.join("dispatch.rs"), disp).expect("write dispatch.rs");

    // Write mod.rs
    let mut mod_rs = String::new();
    mod_rs.push_str("// Statically recompiled Pokemon Yellow ROM banks.\n\n");
    for &b in &active_banks {
        mod_rs.push_str(&format!("pub mod bank_{:02x};\n", b));
    }
    for pm in &all_part_mods {
        mod_rs.push_str(&format!("pub mod {};\n", pm));
    }
    mod_rs.push_str("pub mod dispatch;\n");
    mod_rs.push_str("pub mod ram_code;\n");
    fs::write(out_dir.join("mod.rs"), mod_rs).expect("write mod.rs");

    println!(
        "\nTOTAL: {} active banks, {} blocks, {} instructions, {} code bytes",
        active_banks.len(),
        total_blocks,
        total_instrs,
        total_bytes
    );
}
