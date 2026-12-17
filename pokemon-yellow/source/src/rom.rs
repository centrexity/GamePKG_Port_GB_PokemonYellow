// ROM verification for player-supplied Pokemon Yellow Version (UE) [C][!].
// No ROM bytes are bundled in this package; bytes are read at launch through
// GamePKG's read-only ROM capability grant.

pub const YELLOW_ROM_SIZE: usize = 1024 * 1024;

pub const YELLOW_SHA1: [u8; 20] = [
    0xcc, 0x7d, 0x03, 0x26, 0x2e, 0xbf, 0xaf, 0x2f, 0x06, 0x77, 0x2c, 0x1a, 0x48, 0x0c, 0x7d,
    0x9d, 0x5f, 0x4a, 0x38, 0xe1,
];

pub fn hash_matches(rom_data: &[u8]) -> bool {
    if rom_data.len() != YELLOW_ROM_SIZE {
        return false;
    }
    let checksum = crate::sha1::digest(rom_data);
    let mut index = 0usize;
    while index < 20 {
        if checksum[index] != YELLOW_SHA1[index] {
            return false;
        }
        index += 1;
    }
    true
}
