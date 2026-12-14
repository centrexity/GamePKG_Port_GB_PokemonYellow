// ROM extraction pipeline ported from gen1recomp's RomExtractor.lua.
// Stage 1 emits constants.lua; stage 2 emits tilesets.lua and tile artwork.
// Later stages follow the original 17-stage order.

use crate::cache;
use crate::image;
use crate::json;
use crate::json_build;
use crate::lua_writer;
use crate::manifest_data;
use crate::rom;

fn ex_member_range(bytes: &[u8], wanted: &str) -> Option<(usize, usize)> {
    json::jq_member_range(bytes, wanted)
}

fn ex_symbol(manifest: &[u8], name: &str) -> Option<(usize, usize)> {
    let (symbols_start, symbols_end) = ex_member_range(manifest, "symbols")?;
    let entry = &manifest[symbols_start..symbols_end];
    let (start, end) = ex_member_range(entry, name)?;
    let field = &entry[start..end];
    let bank_item = json::jq_array_item(field, 0)?;
    let address_item = json::jq_array_item(field, 1)?;
    let bank = json::jq_number(&field[bank_item.0..bank_item.1]) as usize;
    let address = json::jq_number(&field[address_item.0..address_item.1]) as usize;
    Some((bank, address))
}

fn ex_sort_u8(values: &mut Vec<u8>) {
    let mut pass = 0usize;
    while pass < values.len() {
        let mut at = 0usize;
        while at + 1 < values.len() {
            if values[at] > values[at + 1] {
                let held = values[at];
                values[at] = values[at + 1];
                values[at + 1] = held;
            }
            at += 1;
        }
        pass += 1;
    }
}

fn ex_unique_u8(values: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len());
    out.resize(0, 0u8);
    let mut index = 0usize;
    while index < values.len() {
        let mut seen = false;
        let mut prior = 0usize;
        while prior < out.len() {
            if out[prior] == values[index] {
                seen = true;
                break;
            }
            prior += 1;
        }
        if !seen {
            let at = out.len();
            out.resize(at + 1, 0u8);
            out[at] = values[index];
        }
        index += 1;
    }
    out
}

fn ex_array_strings(bytes: &[u8]) -> Vec<String> {
    let count = json::jq_array_count(bytes);
    let mut out = Vec::with_capacity(count);
    out.resize(count, String::new());
    let mut index = 0usize;
    while index < count {
        if let Some((start, end)) = json::jq_array_item(bytes, index) {
            out[index] = json::jq_string_value(&bytes[start..end]);
        }
        index += 1;
    }
    out
}

fn ex_member_field(bytes: &[u8], key: &str) -> Option<(usize, usize)> {
    ex_member_range(bytes, key)
}

fn ex_extract_tilesets(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order_slice = match ex_member_field(constants, "tilesetOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let metadata_slice = match ex_member_field(manifest, "tilesets") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let animations_slice = match ex_member_field(manifest, "tileAnimations") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order = ex_array_strings(order_slice);
    let animations = ex_array_strings(animations_slice);
    let metadata_count = json::jq_array_count(metadata_slice);
    if metadata_count != order.len() {
        return false;
    }
    let (header_bank, header_address) = match ex_symbol(manifest, "Tilesets") {
        Some(found) => found,
        None => return false,
    };
    let (warp_bank, warp_address) = match ex_symbol(manifest, "WarpTileIDPointers") {
        Some(found) => found,
        None => return false,
    };
    let (door_bank, mut door_address) = match ex_symbol(manifest, "DoorTileIDPointers") {
        Some(found) => found,
        None => return false,
    };

    let mut doors: Vec<Vec<u8>> = Vec::with_capacity(256);
    while doors.len() < 256 {
        let mut empty = Vec::with_capacity(0);
        empty.resize(0, 0u8);
        doors.resize(doors.len() + 1, empty);
    }
    loop {
        let tileset_id = rom::rom_byte(rom_data, door_bank, door_address) as usize;
        if tileset_id == 0xff {
            break;
        }
        let pointer = rom::rom_word(rom_data, door_bank, door_address + 1);
        doors[tileset_id] = rom::rom_read_terminated(rom_data, door_bank, pointer, 0);
        door_address += 3;
    }

    let mut out_table = json_build::jb_object_begin();
    let mut written: Vec<String> = Vec::with_capacity(order.len());
    written.resize(0, String::new());
    let mut index = 0usize;
    while index < order.len() {
        let const_name = order[index].as_str();
        let spec_range = match json::jq_array_item(metadata_slice, index) {
            Some(found) => found,
            None => return false,
        };
        let spec = &metadata_slice[spec_range.0..spec_range.1];
        let id = match ex_member_field(spec, "id") {
            Some(found) => json::jq_string_value(&spec[found.0..found.1]),
            None => return false,
        };
        if id != const_name {
            return false;
        }
        let image_base = match ex_member_field(spec, "imageBase") {
            Some(found) => json::jq_string_value(&spec[found.0..found.1]),
            None => return false,
        };
        let image_width = match ex_member_field(spec, "imageWidth") {
            Some(found) => json::jq_number(&spec[found.0..found.1]) as usize,
            None => return false,
        };
        let image_height = match ex_member_field(spec, "imageHeight") {
            Some(found) => json::jq_number(&spec[found.0..found.1]) as usize,
            None => return false,
        };
        let block_count = match ex_member_field(spec, "blockCount") {
            Some(found) => json::jq_number(&spec[found.0..found.1]) as usize,
            None => return false,
        };
        let row_address = header_address + index * 12;
        let gfx_bank = rom::rom_byte(rom_data, header_bank, row_address) as usize;
        let block_pointer = rom::rom_word(rom_data, header_bank, row_address + 1);
        let gfx_pointer = rom::rom_word(rom_data, header_bank, row_address + 3);
        let collision_pointer = rom::rom_word(rom_data, header_bank, row_address + 5);
        let counters = rom::rom_slice(rom_data, header_bank, row_address + 7, 3);
        let grass = rom::rom_byte(rom_data, header_bank, row_address + 10);
        let animation_id = rom::rom_byte(rom_data, header_bank, row_address + 11) as usize;
        if animation_id >= animations.len() {
            return false;
        }

        let blocks_raw = rom::rom_slice(rom_data, gfx_bank, block_pointer, block_count * 16);
        let mut blocks = json_build::jb_array_begin();
        let mut block_index = 0usize;
        while block_index < block_count {
            let mut block = json_build::jb_array_begin();
            let mut offset = 0usize;
            while offset < 16 {
                json_build::jb_array_add(&mut block, &json_build::jb_number(blocks_raw[block_index * 16 + offset] as usize));
                offset += 1;
            }
            json_build::jb_array_end(&mut block);
            json_build::jb_array_add(&mut blocks, &block);
            block_index += 1;
        }
        json_build::jb_array_end(&mut blocks);

        let collision_bank = if collision_pointer < 0x4000 { 0usize } else { 1usize };
        let mut walkable = rom::rom_read_terminated(rom_data, collision_bank, collision_pointer, 0xff);
        ex_sort_u8(&mut walkable);
        let warp_pointer = rom::rom_word(rom_data, warp_bank, warp_address + index * 2);
        let mut warp_tiles = rom::rom_read_terminated(rom_data, warp_bank, warp_pointer, 0xff);
        warp_tiles = ex_unique_u8(&warp_tiles);
        ex_sort_u8(&mut warp_tiles);

        let mut already_written = false;
        let mut written_index = 0usize;
        while written_index < written.len() {
            if written[written_index] == image_base {
                already_written = true;
                break;
            }
            written_index += 1;
        }
        if !already_written {
            let byte_length = image_width * image_height / 4;
            let stored_length = if block_pointer >= gfx_pointer {
                block_pointer - gfx_pointer
            } else {
                return false;
            };
            if stored_length > byte_length || (stored_length % 16) != 0 {
                return false;
            }
            let mut pixels = rom::rom_slice(rom_data, gfx_bank, gfx_pointer, byte_length);
            let source = rom::rom_slice(rom_data, gfx_bank, gfx_pointer, stored_length);
            let mut copied = 0usize;
            while copied < stored_length {
                pixels[copied] = source[copied];
                copied += 1;
            }
            let mut padded = stored_length;
            while padded < byte_length {
                pixels[padded] = 0u8;
                padded += 1;
            }
            let mut relative = String::new();
            relative.push_str("assets/generated/tilesets/");
            relative.push_str(image_base.as_str());
            relative.push_str(".png");
            if !image::image_write_2bpp(save_grant, relative.as_str(), &pixels, image_width, image_height) {
                return false;
            }
            let at = written.len();
            written.resize(at + 1, String::new());
            written[at] = image_base.clone();
        }

        let mut counter_tiles = json_build::jb_array_begin();
        let mut counter_index = 0usize;
        while counter_index < counters.len() {
            if counters[counter_index] != 0xff {
                json_build::jb_array_add(&mut counter_tiles, &json_build::jb_number(counters[counter_index] as usize));
            }
            counter_index += 1;
        }
        json_build::jb_array_end(&mut counter_tiles);

        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(const_name));
        let mut source_text = String::from("ROM:Tilesets[");
        source_text.push_str(&json_build::jb_number(index));
        source_text.push(']');
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(&source_text));
        let mut header = json_build::jb_array_begin();
        let mut header_index = 0usize;
        while header_index < 12 {
            json_build::jb_array_add(&mut header, &json_build::jb_number(rom::rom_byte(rom_data, header_bank, row_address + header_index) as usize));
            header_index += 1;
        }
        json_build::jb_array_end(&mut header);
        json_build::jb_object_add(&mut entry, "header", &header);
        let mut image_path = String::from("assets/generated/tilesets/");
        image_path.push_str(image_base.as_str());
        image_path.push_str(".png");
        json_build::jb_object_add(&mut entry, "image", &json_build::jb_string(&image_path));
        json_build::jb_object_add(&mut entry, "imageWidth", &json_build::jb_number(image_width));
        json_build::jb_object_add(&mut entry, "imageHeight", &json_build::jb_number(image_height));
        json_build::jb_object_add(&mut entry, "tilesPerRow", &json_build::jb_number(image_width / 8));
        json_build::jb_object_add(&mut entry, "blocks", &blocks);
        json_build::jb_object_add(&mut entry, "walkable", &json_build::jb_array_of_bytes(&walkable));
        json_build::jb_object_add(&mut entry, "counterTiles", &counter_tiles);
        if grass != 0xff {
            json_build::jb_object_add(&mut entry, "grassTile", &json_build::jb_number(grass as usize));
        }
        let mut door_tiles = doors[index].clone();
        ex_sort_u8(&mut door_tiles);
        json_build::jb_object_add(&mut entry, "doorTiles", &json_build::jb_array_of_bytes(&door_tiles));
        json_build::jb_object_add(&mut entry, "warpTiles", &json_build::jb_array_of_bytes(&warp_tiles));
        json_build::jb_object_add(&mut entry, "animation", &json_build::jb_string(animations[animation_id].as_str()));
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, const_name, &entry);
        index += 1;
    }

    let mut flower = 1usize;
    while flower <= 3 {
        let mut want_name = String::from("FlowerTile");
        want_name.push_str(&json_build::jb_number(flower));
        let (bank, address) = match ex_symbol(manifest, want_name.as_str()) {
            Some(found) => found,
            None => return false,
        };
        let raw = rom::rom_slice(rom_data, bank, address, 16);
        let mut relative = String::from("assets/generated/tilesets/flower");
        relative.push_str(&json_build::jb_number(flower));
        relative.push_str(".png");
        if !image::image_write_2bpp(save_grant, relative.as_str(), &raw, 8, 8) {
            return false;
        }
        flower += 1;
    }
    let (spinner_bank, spinner_address) = match ex_symbol(manifest, "SpinnerArrowAnimTiles") {
        Some(found) => found,
        None => return false,
    };
    let spinner_raw = rom::rom_slice(rom_data, spinner_bank, spinner_address, 64);
    if !image::image_write_2bpp(
        save_grant,
        "assets/generated/tilesets/spinners.png",
        &spinner_raw,
        32,
        8,
    ) {
        return false;
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/tilesets.lua", lua_text.as_bytes())
}

fn ex_push_byte(out: &mut String, byte: u8) {
    let mut buffer = [0u8; 4];
    out.push_str((byte as char).encode_utf8(&mut buffer));
}

fn ex_hex_digit(digit: usize) -> u8 {
    if digit < 10 {
        b'0' + digit as u8
    } else {
        b'A' + (digit - 10) as u8
    }
}

fn ex_hex_byte(byte: u8) -> String {
    let mut out = String::new();
    ex_push_byte(&mut out, ex_hex_digit((byte >> 4) as usize));
    ex_push_byte(&mut out, ex_hex_digit((byte & 0x0f) as usize));
    out
}

fn ex_hex_word(byte: usize) -> String {
    let mut out = String::new();
    ex_push_byte(&mut out, ex_hex_digit((byte >> 12) & 0x0f));
    ex_push_byte(&mut out, ex_hex_digit((byte >> 8) & 0x0f));
    ex_push_byte(&mut out, ex_hex_digit((byte >> 4) & 0x0f));
    ex_push_byte(&mut out, ex_hex_digit(byte & 0x0f));
    out
}

fn ex_string_member(bytes: &[u8], key: &str) -> Option<String> {
    let found = ex_member_field(bytes, key)?;
    Some(json::jq_string_value(&bytes[found.0..found.1]))
}

fn ex_number_member(bytes: &[u8], key: &str) -> Option<usize> {
    let found = ex_member_field(bytes, key)?;
    Some(json::jq_number(&bytes[found.0..found.1]) as usize)
}

fn ex_bool_value(bytes: &[u8]) -> bool {
    let pos = json::jq_space_end(bytes, 0);
    pos + 4 <= bytes.len()
        && bytes[pos] == b't'
        && bytes[pos + 1] == b'r'
        && bytes[pos + 2] == b'u'
        && bytes[pos + 3] == b'e'
}

fn ex_bool_member(bytes: &[u8], key: &str) -> bool {
    match ex_member_field(bytes, key) {
        Some(found) => ex_bool_value(&bytes[found.0..found.1]),
        None => false,
    }
}

fn ex_json_scalar(bytes: &[u8]) -> String {
    let pos = json::jq_space_end(bytes, 0);
    if pos < bytes.len() && bytes[pos] == b'"' {
        json::jq_string_value(bytes)
    } else {
        json_build::jb_number(json::jq_number(bytes) as usize)
    }
}

fn ex_scalar_member(bytes: &[u8], key: &str) -> Option<String> {
    let found = ex_member_field(bytes, key)?;
    Some(ex_json_scalar(&bytes[found.0..found.1]))
}

fn ex_signed_byte(byte: u8) -> i64 {
    if byte >= 0x80 {
        byte as i64 - 0x100
    } else {
        byte as i64
    }
}

fn ex_map_id(order: &[String], byte: u8) -> Option<String> {
    if byte == 0xff {
        return Some(String::from("LAST_MAP"));
    }
    let index = byte as usize;
    if index >= order.len() {
        return None;
    }
    Some(order[index].clone())
}

fn ex_movement_name(byte: u8) -> Option<&'static str> {
    if byte == 0xfe {
        Some("WALK")
    } else if byte == 0xff {
        Some("STAY")
    } else {
        None
    }
}

fn ex_range_name(byte: u8) -> Option<&'static str> {
    if byte == 0x00 {
        Some("ANY_DIR")
    } else if byte == 0x01 {
        Some("UP_DOWN")
    } else if byte == 0x02 {
        Some("LEFT_RIGHT")
    } else if byte == 0x10 {
        Some("BOULDER_MOVEMENT_BYTE_2")
    } else if byte == 0xd0 {
        Some("DOWN")
    } else if byte == 0xd1 {
        Some("UP")
    } else if byte == 0xd2 {
        Some("LEFT")
    } else if byte == 0xd3 {
        Some("RIGHT")
    } else if byte == 0xff {
        Some("NONE")
    } else {
        None
    }
}

fn ex_extract_maps(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let map_order_slice = match ex_member_field(constants, "mapOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let dimensions_slice = match ex_member_field(constants, "maps") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let metadata_slice = match ex_member_field(manifest, "maps") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let tilesets_slice = match ex_member_field(constants, "tilesetOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let sprites_slice = match ex_member_field(constants, "spriteOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let map_order = ex_array_strings(map_order_slice);
    let tilesets = ex_array_strings(tilesets_slice);
    let sprites = ex_array_strings(sprites_slice);
    let keys = json::jq_object_keys(metadata_slice);
    let mut out_table = json_build::jb_object_begin();
    let direction_names = ["north", "south", "west", "east"];
    let direction_flags = [8usize, 4usize, 2usize, 1usize];

    let mut map_index = 0usize;
    while map_index < keys.len() {
        let const_name = keys[map_index].as_str();
        let spec_range = match ex_member_field(metadata_slice, const_name) {
            Some(found) => found,
            None => return false,
        };
        let spec = &metadata_slice[spec_range.0..spec_range.1];
        let dims_range = match ex_member_field(dimensions_slice, const_name) {
            Some(found) => found,
            None => return false,
        };
        let dims = &dimensions_slice[dims_range.0..dims_range.1];
        let label = match ex_string_member(spec, "label") {
            Some(found) => found,
            None => return false,
        };
        let block_length = match ex_number_member(spec, "blockLength") {
            Some(found) => found,
            None => return false,
        };
        let dim_width = match ex_number_member(dims, "width") {
            Some(found) => found,
            None => return false,
        };
        let dim_height = match ex_number_member(dims, "height") {
            Some(found) => found,
            None => return false,
        };
        let map_table_index = match ex_number_member(dims, "index") {
            Some(found) => found,
            None => return false,
        };
        let mut symbol_name = String::from(label.as_str());
        symbol_name.push_str("_h");
        let (header_bank, header_address) = match ex_symbol(manifest, symbol_name.as_str()) {
            Some(found) => found,
            None => return false,
        };
        let tileset_id = rom::rom_byte(rom_data, header_bank, header_address) as usize;
        let height = rom::rom_byte(rom_data, header_bank, header_address + 1) as usize;
        let width = rom::rom_byte(rom_data, header_bank, header_address + 2) as usize;
        if width != dim_width || height != dim_height || tileset_id >= tilesets.len() {
            return false;
        }
        let block_pointer = rom::rom_word(rom_data, header_bank, header_address + 3);
        let connection_flags = rom::rom_byte(rom_data, header_bank, header_address + 9);
        let header_bytes = rom::rom_slice(rom_data, header_bank, header_address, 10);
        let connection_start = header_address + 10;
        let mut cursor = connection_start;

        let mut north_connection = String::new();
        let mut south_connection = String::new();
        let mut west_connection = String::new();
        let mut east_connection = String::new();
        let mut direction_index = 0usize;
        while direction_index < direction_names.len() {
            if connection_flags & (direction_flags[direction_index] as u8) != 0 {
                let target_id = rom::rom_byte(rom_data, header_bank, cursor);
                let y_offset = ex_signed_byte(rom::rom_byte(rom_data, header_bank, cursor + 7));
                let x_offset = ex_signed_byte(rom::rom_byte(rom_data, header_bank, cursor + 8));
                let encoded = if direction_index < 2 { x_offset } else { y_offset };
                if encoded % 2 != 0 {
                    return false;
                }
                let target = match ex_map_id(&map_order, target_id) {
                    Some(found) => found,
                    None => return false,
                };
                let mut connection = json_build::jb_object_begin();
                json_build::jb_object_add(
                    &mut connection,
                    "map",
                    &json_build::jb_string(target.as_str()),
                );
                json_build::jb_object_add(
                    &mut connection,
                    "offset",
                    &json_build::jb_signed(-encoded / 2),
                );
                json_build::jb_object_end(&mut connection);
                if direction_index == 0 {
                    north_connection = connection;
                } else if direction_index == 1 {
                    south_connection = connection;
                } else if direction_index == 2 {
                    west_connection = connection;
                } else {
                    east_connection = connection;
                }
                cursor += 11;
            }
            direction_index += 1;
        }
        if connection_flags & 0xf0 != 0 {
            return false;
        }
        let connection_bytes = rom::rom_slice(
            rom_data,
            header_bank,
            connection_start,
            cursor - connection_start,
        );
        let mut connections = json_build::jb_object_begin();
        if east_connection.len() > 0 {
            json_build::jb_object_add(&mut connections, "east", &east_connection);
        }
        if north_connection.len() > 0 {
            json_build::jb_object_add(&mut connections, "north", &north_connection);
        }
        if south_connection.len() > 0 {
            json_build::jb_object_add(&mut connections, "south", &south_connection);
        }
        if west_connection.len() > 0 {
            json_build::jb_object_add(&mut connections, "west", &west_connection);
        }
        json_build::jb_object_end(&mut connections);

        let object_pointer = rom::rom_word(rom_data, header_bank, cursor);
        let mut object_cursor = object_pointer;
        let border_block = rom::rom_byte(rom_data, header_bank, object_cursor);
        object_cursor += 1;
        let warp_count = rom::rom_byte(rom_data, header_bank, object_cursor) as usize;
        object_cursor += 1;
        let mut warps = json_build::jb_array_begin();
        let mut warp_index = 0usize;
        while warp_index < warp_count {
            let row = rom::rom_slice(rom_data, header_bank, object_cursor, 4);
            let dest_map = match ex_map_id(&map_order, row[3]) {
                Some(found) => found,
                None => return false,
            };
            let mut warp = json_build::jb_object_begin();
            json_build::jb_object_add(&mut warp, "destMap", &json_build::jb_string(dest_map.as_str()));
            json_build::jb_object_add(
                &mut warp,
                "destWarp",
                &json_build::jb_number(row[2] as usize + 1),
            );
            json_build::jb_object_add(&mut warp, "x", &json_build::jb_number(row[1] as usize));
            json_build::jb_object_add(&mut warp, "y", &json_build::jb_number(row[0] as usize));
            json_build::jb_object_end(&mut warp);
            json_build::jb_array_add(&mut warps, &warp);
            object_cursor += 4;
            warp_index += 1;
        }
        json_build::jb_array_end(&mut warps);

        let sign_count = rom::rom_byte(rom_data, header_bank, object_cursor) as usize;
        object_cursor += 1;
        let sign_texts_range = match ex_member_field(spec, "signTexts") {
            Some(found) => found,
            None => return false,
        };
        let sign_texts = ex_array_strings(&spec[sign_texts_range.0..sign_texts_range.1]);
        if sign_count != sign_texts.len() {
            return false;
        }
        let mut signs = json_build::jb_array_begin();
        let mut sign_index = 0usize;
        while sign_index < sign_texts.len() {
            let row = rom::rom_slice(rom_data, header_bank, object_cursor, 3);
            let mut sign = json_build::jb_object_begin();
            json_build::jb_object_add(&mut sign, "text", &json_build::jb_string(sign_texts[sign_index].as_str()));
            json_build::jb_object_add(&mut sign, "x", &json_build::jb_number(row[1] as usize));
            json_build::jb_object_add(&mut sign, "y", &json_build::jb_number(row[0] as usize));
            json_build::jb_object_end(&mut sign);
            json_build::jb_array_add(&mut signs, &sign);
            object_cursor += 3;
            sign_index += 1;
        }
        json_build::jb_array_end(&mut signs);

        let object_count = rom::rom_byte(rom_data, header_bank, object_cursor) as usize;
        object_cursor += 1;
        let objects_range = match ex_member_field(spec, "objects") {
            Some(found) => found,
            None => return false,
        };
        let objects_spec = &spec[objects_range.0..objects_range.1];
        if object_count != json::jq_array_count(objects_spec) {
            return false;
        }
        let mut objects = json_build::jb_array_begin();
        let mut object_index = 0usize;
        while object_index < object_count {
            let spec_item = match json::jq_array_item(objects_spec, object_index) {
                Some(found) => found,
                None => return false,
            };
            let object_spec = &objects_spec[spec_item.0..spec_item.1];
            let row = rom::rom_slice(rom_data, header_bank, object_cursor, 6);
            let sprite_id = row[0] as usize;
            let movement = match ex_movement_name(row[3]) {
                Some(found) => found,
                None => return false,
            };
            let range = match ex_range_name(row[4]) {
                Some(found) => found,
                None => return false,
            };
            if sprite_id < 1 || sprite_id > sprites.len() {
                return false;
            }
            let text_name = match ex_string_member(object_spec, "text") {
                Some(found) => found,
                None => return false,
            };
            let mut object = json_build::jb_object_begin();
            json_build::jb_object_add(&mut object, "index", &json_build::jb_number(object_index + 1));
            json_build::jb_object_add(&mut object, "movement", &json_build::jb_string(movement));
            json_build::jb_object_add(
                &mut object,
                "sprite",
                &json_build::jb_string(sprites[sprite_id - 1].as_str()),
            );
            json_build::jb_object_add(&mut object, "range", &json_build::jb_string(range));
            json_build::jb_object_add(&mut object, "text", &json_build::jb_string(text_name.as_str()));
            json_build::jb_object_add(
                &mut object,
                "x",
                &json_build::jb_signed(row[2] as i64 - 4),
            );
            json_build::jb_object_add(
                &mut object,
                "y",
                &json_build::jb_signed(row[1] as i64 - 4),
            );
            object_cursor += 6;
            if row[5] & 0x80 != 0 {
                let item = match ex_string_member(object_spec, "item") {
                    Some(found) => found,
                    None => return false,
                };
                json_build::jb_object_add(&mut object, "item", &json_build::jb_string(item.as_str()));
                object_cursor += 1;
            } else if row[5] & 0x40 != 0 {
                let extra = rom::rom_slice(rom_data, header_bank, object_cursor, 2);
                object_cursor += 2;
                match ex_string_member(object_spec, "trainerClass") {
                    Some(trainer_class) => {
                        json_build::jb_object_add(
                            &mut object,
                            "trainerClass",
                            &json_build::jb_string(trainer_class.as_str()),
                        );
                        let party = match ex_scalar_member(object_spec, "trainerParty") {
                            Some(found) => found,
                            None => json_build::jb_number(extra[1] as usize),
                        };
                        json_build::jb_object_add(&mut object, "trainerParty", &party);
                    }
                    None => match ex_string_member(object_spec, "pokemon") {
                        Some(pokemon) => {
                            json_build::jb_object_add(
                                &mut object,
                                "pokemon",
                                &json_build::jb_string(pokemon.as_str()),
                            );
                            json_build::jb_object_add(
                                &mut object,
                                "level",
                                &json_build::jb_number(extra[1] as usize),
                            );
                        }
                        None => return false,
                    },
                }
            } else if ex_member_field(object_spec, "item").is_some()
                || ex_member_field(object_spec, "trainerClass").is_some()
                || ex_member_field(object_spec, "pokemon").is_some()
            {
                return false;
            }
            if let Some(name) = ex_string_member(object_spec, "name") {
                json_build::jb_object_add(&mut object, "name", &json_build::jb_string(name.as_str()));
            }
            if ex_member_field(object_spec, "hidden").is_some() {
                json_build::jb_object_add(
                    &mut object,
                    "hidden",
                    &json_build::jb_boolean(ex_bool_member(object_spec, "hidden")),
                );
            }
            json_build::jb_object_end(&mut object);
            json_build::jb_array_add(&mut objects, &object);
            object_index += 1;
        }
        json_build::jb_array_end(&mut objects);

        if block_length > width * height {
            return false;
        }
        let source_blocks = rom::rom_slice(rom_data, header_bank, block_pointer, block_length);
        let mut blocks = json_build::jb_array_begin();
        let mut blocks_written = 0usize;
        let mut block_index = 0usize;
        while block_index < source_blocks.len() {
            json_build::jb_array_add(&mut blocks, &json_build::jb_number(source_blocks[block_index] as usize));
            blocks_written += 1;
            block_index += 1;
        }
        while blocks_written < width * height {
            json_build::jb_array_add(&mut blocks, &json_build::jb_number(border_block as usize));
            blocks_written += 1;
        }
        json_build::jb_array_end(&mut blocks);

        let mut source = String::from("ROM:");
        source.push_str(&ex_hex_byte(header_bank as u8));
        source.push(':');
        source.push_str(&ex_hex_word(header_address));
        let mut sram = json_build::jb_object_begin();
        let object_bytes = rom::rom_slice(
            rom_data,
            header_bank,
            object_pointer,
            object_cursor - object_pointer,
        );
        json_build::jb_object_add(
            &mut sram,
            "connections",
            &json_build::jb_array_of_bytes(&connection_bytes),
        );
        json_build::jb_object_add(
            &mut sram,
            "header",
            &json_build::jb_array_of_bytes(&header_bytes),
        );
        json_build::jb_object_add(
            &mut sram,
            "objects",
            &json_build::jb_array_of_bytes(&object_bytes),
        );
        json_build::jb_object_end(&mut sram);

        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "blocks", &blocks);
        json_build::jb_object_add(
            &mut entry,
            "borderBlock",
            &json_build::jb_number(border_block as usize),
        );
        json_build::jb_object_add(&mut entry, "connections", &connections);
        json_build::jb_object_add(&mut entry, "height", &json_build::jb_number(height));
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(const_name));
        json_build::jb_object_add(&mut entry, "index", &json_build::jb_number(map_table_index));
        json_build::jb_object_add(&mut entry, "label", &json_build::jb_string(label.as_str()));
        json_build::jb_object_add(&mut entry, "objects", &objects);
        json_build::jb_object_add(&mut entry, "signs", &signs);
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        json_build::jb_object_add(&mut entry, "sram", &sram);
        json_build::jb_object_add(
            &mut entry,
            "tileset",
            &json_build::jb_string(tilesets[tileset_id].as_str()),
        );
        json_build::jb_object_add(&mut entry, "warps", &warps);
        json_build::jb_object_add(&mut entry, "width", &json_build::jb_number(width));
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, const_name, &entry);
        map_index += 1;
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    if !cache::cache_write(save_grant, "data/generated/maps.lua", lua_text.as_bytes()) {
        return false;
    }
    true
}

fn ex_extract_font(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let (font_bank, font_address) = match ex_symbol(manifest, "FontGraphics") {
        Some(found) => found,
        None => return false,
    };
    let font_raw = rom::rom_slice(rom_data, font_bank, font_address, 128 * 8);
    let font_pixels = image::image_decode_1bpp_mask(&font_raw, 128, 64);
    if !image::image_write_pixels(
        save_grant,
        "assets/generated/fonts/font.png",
        &font_pixels,
        128,
        64,
    ) {
        return false;
    }

    let (text_box_bank, text_box_address) = match ex_symbol(manifest, "TextBoxGraphics") {
        Some(found) => found,
        None => return false,
    };
    let text_box_raw = rom::rom_slice(rom_data, text_box_bank, text_box_address, 32 * 16);
    let shaded = image::image_decode_2bpp(&text_box_raw, 128, 16, false);
    let mut extra = Vec::with_capacity(128 * 16 * 4);
    extra.resize(128 * 16 * 4, 0u8);
    let mut pixel_index = 0usize;
    while pixel_index < 128 * 16 {
        if shaded[pixel_index * 4] < 128 {
            extra[pixel_index * 4 + 3] = 255u8;
        }
        pixel_index += 1;
    }

    let (pokedex_bank, pokedex_address) = match ex_symbol(manifest, "PokedexTileGraphics") {
        Some(found) => found,
        None => return false,
    };
    let pokedex_raw = rom::rom_slice(rom_data, pokedex_bank, pokedex_address, 32);
    let dex = image::image_decode_2bpp(&pokedex_raw, 16, 8, false);
    let mut dex_y = 0usize;
    while dex_y < 8 {
        let mut dex_x = 0usize;
        while dex_x < 16 {
            let source = (dex_y * 16 + dex_x) * 4;
            let target = (dex_y * 128 + dex_x) * 4;
            if dex[source] < 128 {
                extra[target + 3] = 255u8;
            } else {
                extra[target + 3] = 0u8;
            }
            dex_x += 1;
        }
        dex_y += 1;
    }
    if !image::image_write_pixels(
        save_grant,
        "assets/generated/fonts/font_extra.png",
        &extra,
        128,
        16,
    ) {
        return false;
    }

    let mut ed_path = false;
    match ex_symbol(manifest, "ED_Tile") {
        Some((ed_bank, ed_address)) => {
            let ed_raw = rom::rom_slice(rom_data, ed_bank, ed_address, 8);
            let ed_pixels = image::image_decode_1bpp_mask(&ed_raw, 8, 8);
            if !image::image_write_pixels(
                save_grant,
                "assets/generated/fonts/ed.png",
                &ed_pixels,
                8,
                8,
            ) {
                return false;
            }
            ed_path = true;
        }
        None => {}
    }

    let (bold_bank, bold_address) = match ex_symbol(manifest, "PTile") {
        Some(found) => found,
        None => return false,
    };
    let bold_raw = rom::rom_slice(rom_data, bold_bank, bold_address, 8);
    let bold_pixels = image::image_decode_1bpp_mask(&bold_raw, 8, 8);
    if !image::image_write_pixels(
        save_grant,
        "assets/generated/fonts/bold_p.png",
        &bold_pixels,
        8,
        8,
    ) {
        return false;
    }

    let charmap_range = match ex_member_field(manifest, "fontCharmap") {
        Some(found) => found,
        None => return false,
    };
    let mut charmap_json = String::new();
    json::jq_write_utf8(&mut charmap_json, &manifest[charmap_range.0..charmap_range.1]);

    let mut out_table = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out_table, "charmap", &charmap_json);
    json_build::jb_object_add(&mut out_table, "extraBase", &json_build::jb_number(0x60));
    json_build::jb_object_add(&mut out_table, "glyphsPerRow", &json_build::jb_number(16));
    json_build::jb_object_add(
        &mut out_table,
        "image",
        &json_build::jb_string("assets/generated/fonts/font.png"),
    );
    if ed_path {
        json_build::jb_object_add(
            &mut out_table,
            "imageEd",
            &json_build::jb_string("assets/generated/fonts/ed.png"),
        );
    }
    json_build::jb_object_add(
        &mut out_table,
        "imageExtra",
        &json_build::jb_string("assets/generated/fonts/font_extra.png"),
    );
    json_build::jb_object_add(&mut out_table, "mainBase", &json_build::jb_number(0x80));
    json_build::jb_object_add(
        &mut out_table,
        "source",
        &json_build::jb_string("ROM:FontGraphics, TextBoxGraphics, PokedexTileGraphics"),
    );
    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/font.lua", lua_text.as_bytes())
}

fn ex_sprite_sheet_length(
    width: usize,
    height: usize,
    first_half: usize,
) -> Option<(usize, usize, usize)> {
    let mut byte_length = width * height / 4;
    let mut sheet_height = height;
    let mut frames = sheet_height / 16;
    let mut expected = first_half * if frames >= 6 { 2usize } else { 1usize };
    if byte_length < expected {
        byte_length = expected;
        if (byte_length * 4) % width != 0 {
            return None;
        }
        sheet_height = byte_length * 4 / width;
        frames = sheet_height / 16;
        expected = first_half * if frames >= 6 { 2usize } else { 1usize };
        if byte_length != expected {
            return None;
        }
    }
    Some((byte_length, sheet_height, frames))
}

fn ex_write_sprite_sheet(
    save_grant: u64,
    rom_data: &[u8],
    bank: usize,
    address: usize,
    length: usize,
    width: usize,
    height: usize,
    base: &str,
) -> bool {
    let raw = rom::rom_slice(rom_data, bank, address, length);
    let mut relative = String::from("assets/generated/sprites/");
    relative.push_str(base);
    relative.push_str(".png");
    image::image_write_2bpp_transparent(save_grant, relative.as_str(), &raw, width, height)
}

fn ex_extract_sprites(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order_slice = match ex_member_field(constants, "spriteOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let sprites_slice = match ex_member_field(manifest, "sprites") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let metadata_slice = match ex_member_field(sprites_slice, "order") {
        Some(found) => &sprites_slice[found.0..found.1],
        None => return false,
    };
    let bike_slice = match ex_member_field(sprites_slice, "bike") {
        Some(found) => &sprites_slice[found.0..found.1],
        None => return false,
    };
    let order = ex_array_strings(order_slice);
    let metadata_count = json::jq_array_count(metadata_slice);
    if metadata_count != order.len() {
        return false;
    }
    let (pointer_bank, pointer_address) = match ex_symbol(manifest, "SpriteSheetPointerTable") {
        Some(found) => found,
        None => return false,
    };
    let mut out_table = json_build::jb_object_begin();
    let mut written = Vec::with_capacity(order.len());
    written.resize(0, String::new());
    let mut index = 0usize;
    while index < order.len() {
        let const_name = order[index].clone();
        let metadata_item = match json::jq_array_item(metadata_slice, index) {
            Some(found) => found,
            None => return false,
        };
        let spec = &metadata_slice[metadata_item.0..metadata_item.1];
        let id = match ex_string_member(spec, "id") {
            Some(found) => found,
            None => return false,
        };
        if id != const_name {
            return false;
        }
        let base = match ex_string_member(spec, "imageBase") {
            Some(found) => found,
            None => return false,
        };
        let width = match ex_number_member(spec, "imageWidth") {
            Some(found) => found,
            None => return false,
        };
        let nominal_height = match ex_number_member(spec, "imageHeight") {
            Some(found) => found,
            None => return false,
        };
        let row_address = pointer_address + index * 4;
        let pointer = rom::rom_word(rom_data, pointer_bank, row_address);
        let first_half = rom::rom_byte(rom_data, pointer_bank, row_address + 2) as usize;
        let bank = rom::rom_byte(rom_data, pointer_bank, row_address + 3) as usize;
        let lengths = match ex_sprite_sheet_length(width, nominal_height, first_half) {
            Some(found) => found,
            None => return false,
        };
        let mut already_written = false;
        let mut written_index = 0usize;
        while written_index < written.len() {
            if written[written_index] == base {
                already_written = true;
                break;
            }
            written_index += 1;
        }
        if !already_written {
            if !ex_write_sprite_sheet(
                save_grant,
                rom_data,
                bank,
                pointer,
                lengths.0,
                width,
                lengths.1,
                base.as_str(),
            ) {
                return false;
            }
            let at = written.len();
            written.resize(at + 1, String::new());
            written[at] = base.clone();
        }
        let mut source = String::from("ROM:SpriteSheetPointerTable[");
        source.push_str(&json_build::jb_number(index));
        source.push(']');
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "frames", &json_build::jb_number(lengths.2));
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(const_name.as_str()));
        let mut image_path = String::from("assets/generated/sprites/");
        image_path.push_str(base.as_str());
        image_path.push_str(".png");
        json_build::jb_object_add(&mut entry, "image", &json_build::jb_string(&image_path));
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        json_build::jb_object_add(
            &mut entry,
            "walker",
            &json_build::jb_boolean(lengths.2 >= 6),
        );
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, const_name.as_str(), &entry);
        index += 1;
    }

    let bike_label = match ex_string_member(bike_slice, "label") {
        Some(found) => found,
        None => return false,
    };
    let bike_base = match ex_string_member(bike_slice, "imageBase") {
        Some(found) => found,
        None => return false,
    };
    let bike_width = match ex_number_member(bike_slice, "imageWidth") {
        Some(found) => found,
        None => return false,
    };
    let bike_height = match ex_number_member(bike_slice, "imageHeight") {
        Some(found) => found,
        None => return false,
    };
    let (bike_bank, bike_address) = match ex_symbol(manifest, bike_label.as_str()) {
        Some(found) => found,
        None => return false,
    };
    if !ex_write_sprite_sheet(
        save_grant,
        rom_data,
        bike_bank,
        bike_address,
        bike_width * bike_height / 4,
        bike_width,
        bike_height,
        bike_base.as_str(),
    ) {
        return false;
    }
    let bike_frames = bike_height / 16;
    let mut bike_entry = json_build::jb_object_begin();
    json_build::jb_object_add(&mut bike_entry, "frames", &json_build::jb_number(bike_frames));
    json_build::jb_object_add(
        &mut bike_entry,
        "id",
        &json_build::jb_string("SPRITE_RED_BIKE"),
    );
    let mut bike_image = String::from("assets/generated/sprites/");
    bike_image.push_str(bike_base.as_str());
    bike_image.push_str(".png");
    json_build::jb_object_add(&mut bike_entry, "image", &json_build::jb_string(&bike_image));
    json_build::jb_object_add(
        &mut bike_entry,
        "source",
        &json_build::jb_string("ROM:RedBikeSprite"),
    );
    json_build::jb_object_add(&mut bike_entry, "walker", &json_build::jb_boolean(bike_frames >= 6));
    json_build::jb_object_end(&mut bike_entry);
    json_build::jb_object_add(&mut out_table, "SPRITE_RED_BIKE", &bike_entry);

    match ex_member_field(sprites_slice, "surfPikachu") {
        Some(surf_range) => {
            let surf_spec = &sprites_slice[surf_range.0..surf_range.1];
            let surf_label = match ex_string_member(surf_spec, "label") {
                Some(found) => found,
                None => return false,
            };
            match ex_symbol(manifest, surf_label.as_str()) {
                Some((surf_bank, surf_address)) => {
                    let surf_base = match ex_string_member(surf_spec, "imageBase") {
                        Some(found) => found,
                        None => return false,
                    };
                    let surf_width = match ex_number_member(surf_spec, "imageWidth") {
                        Some(found) => found,
                        None => return false,
                    };
                    let surf_height = match ex_number_member(surf_spec, "imageHeight") {
                        Some(found) => found,
                        None => return false,
                    };
                    if !ex_write_sprite_sheet(
                        save_grant,
                        rom_data,
                        surf_bank,
                        surf_address,
                        surf_width * surf_height / 4,
                        surf_width,
                        surf_height,
                        surf_base.as_str(),
                    ) {
                        return false;
                    }
                    let surf_frames = surf_height / 16;
                    let mut surf_source = String::from("ROM:");
                    surf_source.push_str(surf_label.as_str());
                    let mut surf_image = String::from("assets/generated/sprites/");
                    surf_image.push_str(surf_base.as_str());
                    surf_image.push_str(".png");
                    let mut surf_entry = json_build::jb_object_begin();
                    json_build::jb_object_add(
                        &mut surf_entry,
                        "frames",
                        &json_build::jb_number(surf_frames),
                    );
                    json_build::jb_object_add(
                        &mut surf_entry,
                        "id",
                        &json_build::jb_string("SPRITE_SURFING_PIKACHU"),
                    );
                    json_build::jb_object_add(
                        &mut surf_entry,
                        "image",
                        &json_build::jb_string(&surf_image),
                    );
                    json_build::jb_object_add(
                        &mut surf_entry,
                        "source",
                        &json_build::jb_string(&surf_source),
                    );
                    json_build::jb_object_add(
                        &mut surf_entry,
                        "walker",
                        &json_build::jb_boolean(surf_frames >= 6),
                    );
                    json_build::jb_object_end(&mut surf_entry);
                    json_build::jb_object_add(
                        &mut out_table,
                        "SPRITE_SURFING_PIKACHU",
                        &surf_entry,
                    );
                }
                None => {}
            }
        }
        None => {}
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/sprites.lua", lua_text.as_bytes())
}

fn ex_hex_value(value: usize) -> String {
    let digits = b"0123456789ABCDEF";
    let mut out = String::from("_");
    let high = ((value >> 4) & 0x0f) as usize;
    let low = (value & 0x0f) as usize;
    out.push(digits[high] as char);
    out.push(digits[low] as char);
    out
}

fn ex_hex(prefix: &str, value: usize) -> String {
    let mut out = String::from(prefix);
    out.push_str(ex_hex_value(value).as_str());
    out
}

fn ex_byte_token(value: u8) -> String {
    let mut out = String::from("{BYTE:");
    let digits = b"0123456789ABCDEF";
    let high = ((value >> 4) & 0x0f) as usize;
    let low = (value & 0x0f) as usize;
    out.push(digits[high] as char);
    out.push(digits[low] as char);
    out.push('}');
    out
}

fn ex_type_name(constants: &[u8], value: usize) -> String {
    let types_range = match ex_member_field(constants, "types") {
        Some(found) => found,
        None => return ex_hex("TYPE", value),
    };
    let types = &constants[types_range.0..types_range.1];
    let keys = json::jq_object_keys(types);
    let mut index = 0usize;
    while index < keys.len() {
        let member = match ex_member_field(types, keys[index].as_str()) {
            Some(found) => found,
            None => {
                index += 1;
                continue;
            }
        };
        if json::jq_number(&types[member.0..member.1]) as usize == value {
            return keys[index].clone();
        }
        index += 1;
    }
    ex_hex("TYPE", value)
}

fn ex_charmap_value(charmap: &[u8], value: u8) -> String {
    let key = json_build::jb_number(value as usize);
    match ex_member_field(charmap, key.as_str()) {
        Some(found) => json::jq_string_value(&charmap[found.0..found.1]),
        None => ex_byte_token(value),
    }
}

fn ex_read_string(
    rom_data: &[u8],
    bank: usize,
    address: usize,
    charmap: &[u8],
    stop: u8,
    max_length: usize,
) -> Option<(String, usize)> {
    let mut out = String::new();
    let mut offset = 0usize;
    while offset < max_length {
        let value = rom::rom_byte(rom_data, bank, address + offset);
        if value == stop {
            return Some((out, offset + 1));
        }
        out.push_str(ex_charmap_value(charmap, value).as_str());
        offset += 1;
    }
    None
}

fn ex_round_ratio(numerator: usize, denominator: usize) -> usize {
    (numerator * 2 + denominator) / (denominator * 2)
}

fn ex_animation_flags(manifest: &[u8], rom_data: &[u8], count: usize) -> Option<Vec<(bool, bool)>> {
    let (pointer_bank, pointer_address) = ex_symbol(manifest, "AttackAnimationPointers")?;
    let mut flags = Vec::with_capacity(count);
    flags.resize(count, (false, false));
    let mut index = 0usize;
    while index < count {
        let mut address = rom::rom_word(rom_data, pointer_bank, pointer_address + index * 2);
        let mut shake = false;
        let mut flash = false;
        let mut ended = false;
        let mut steps = 0usize;
        while steps < 256 {
            let first = rom::rom_byte(rom_data, pointer_bank, address);
            if first == 0xff {
                ended = true;
                break;
            }
            if first >= 0xd8 {
                if first == 0xfb {
                    shake = true;
                }
                if first == 0xf8 || first == 0xfe {
                    flash = true;
                }
                address += 2;
            } else {
                address += 3;
            }
            steps += 1;
        }
        if !ended {
            return None;
        }
        flags[index] = (shake, flash);
        index += 1;
    }
    Some(flags)
}

fn ex_extract_moves(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order_slice = match ex_member_field(constants, "moveOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let effects_slice = match ex_member_field(manifest, "moveEffects") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let charmap_slice = match ex_member_field(manifest, "charmap") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let sfx_slice = match ex_member_field(manifest, "sfxKeys") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let (moves_bank, moves_address) = match ex_symbol(manifest, "Moves") {
        Some(found) => found,
        None => return false,
    };
    let (names_bank, mut names_address) = match ex_symbol(manifest, "MoveNames") {
        Some(found) => found,
        None => return false,
    };
    let (sounds_bank, sounds_address) = match ex_symbol(manifest, "MoveSoundTable") {
        Some(found) => found,
        None => return false,
    };
    let order = ex_array_strings(order_slice);
    let effects = ex_array_strings(effects_slice);
    let flags = match ex_animation_flags(manifest, rom_data, order.len()) {
        Some(found) => found,
        None => return false,
    };
    let mut decoded_names = Vec::with_capacity(order.len());
    decoded_names.resize(order.len(), String::new());
    let mut name_index = 0usize;
    while name_index < order.len() {
        let decoded = match ex_read_string(
            rom_data,
            names_bank,
            names_address,
            charmap_slice,
            0x50,
            32,
        ) {
            Some(found) => found,
            None => return false,
        };
        decoded_names[name_index] = decoded.0;
        names_address += decoded.1;
        name_index += 1;
    }

    let mut out_table = json_build::jb_object_begin();
    let mut index = 0usize;
    while index < order.len() {
        let move_id = order[index].clone();
        let move_row = rom::rom_slice(rom_data, moves_bank, moves_address + index * 6, 6);
        if move_row[0] as usize != index + 1 {
            return false;
        }
        let effect_index = move_row[1] as usize;
        let effect_name = if effect_index < effects.len() {
            effects[effect_index].clone()
        } else {
            ex_hex("EFFECT", effect_index)
        };
        let type_name = ex_type_name(constants, move_row[3] as usize);
        let sound_id = rom::rom_byte(rom_data, sounds_bank, sounds_address + index * 3) as usize;
        let pitch = rom::rom_byte(rom_data, sounds_bank, sounds_address + index * 3 + 1) as usize;
        let tempo = rom::rom_byte(rom_data, sounds_bank, sounds_address + index * 3 + 2) as usize;
        let sound_key = json_build::jb_number(sound_id);
        let sound_name = match ex_member_field(sfx_slice, sound_key.as_str()) {
            Some(found) => json::jq_string_value(&sfx_slice[found.0..found.1]),
            None => ex_hex("SFX", sound_id),
        };
        let mut anim = json_build::jb_object_begin();
        json_build::jb_object_add(&mut anim, "pitch", &json_build::jb_number(pitch));
        json_build::jb_object_add(&mut anim, "sound", &json_build::jb_string(sound_name.as_str()));
        json_build::jb_object_add(&mut anim, "tempo", &json_build::jb_number(tempo));
        if flags[index].0 {
            json_build::jb_object_add(&mut anim, "shake", &json_build::jb_boolean(true));
        }
        if flags[index].1 {
            json_build::jb_object_add(&mut anim, "flash", &json_build::jb_boolean(true));
        }
        json_build::jb_object_end(&mut anim);

        let mut source = String::from("ROM:Moves[");
        source.push_str(&json_build::jb_number(index + 1));
        source.push(']');
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "accuracy", &json_build::jb_number(ex_round_ratio(move_row[4] as usize * 100, 255)));
        json_build::jb_object_add(&mut entry, "anim", &anim);
        json_build::jb_object_add(&mut entry, "effect", &json_build::jb_string(effect_name.as_str()));
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(move_id.as_str()));
        json_build::jb_object_add(&mut entry, "index", &json_build::jb_number(index + 1));
        json_build::jb_object_add(&mut entry, "name", &json_build::jb_string(decoded_names[index].as_str()));
        json_build::jb_object_add(&mut entry, "power", &json_build::jb_number(move_row[2] as usize));
        json_build::jb_object_add(&mut entry, "pp", &json_build::jb_number(move_row[5] as usize));
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        json_build::jb_object_add(&mut entry, "type", &json_build::jb_string(type_name.as_str()));
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, move_id.as_str(), &entry);
        index += 1;
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/moves.lua", lua_text.as_bytes())
}

fn ex_extract_battle_anims(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let move_order_slice = match ex_member_field(constants, "moveOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let metadata = match ex_member_field(manifest, "battleAnimations") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let base_coord_count = match ex_number_member(metadata, "baseCoordCount") {
        Some(found) => found,
        None => return false,
    };
    let frame_block_count = match ex_number_member(metadata, "frameBlockCount") {
        Some(found) => found,
        None => return false,
    };
    let subanim_count = match ex_number_member(metadata, "subanimCount") {
        Some(found) => found,
        None => return false,
    };
    let move_count = match ex_number_member(metadata, "moveCount") {
        Some(found) => found,
        None => return false,
    };
    let first_special = match ex_number_member(metadata, "firstSpecialEffect") {
        Some(found) => found,
        None => return false,
    };
    if json::jq_array_count(move_order_slice) != move_count {
        return false;
    }
    let subanim_types_slice = match ex_member_field(metadata, "subanimTypes") {
        Some(found) => &metadata[found.0..found.1],
        None => return false,
    };
    let misc_slice = match ex_member_field(metadata, "miscAnimations") {
        Some(found) => &metadata[found.0..found.1],
        None => return false,
    };
    let special_slice = match ex_member_field(metadata, "specialEffects") {
        Some(found) => &metadata[found.0..found.1],
        None => return false,
    };
    let tilesheets_slice = match ex_member_field(metadata, "tilesheets") {
        Some(found) => &metadata[found.0..found.1],
        None => return false,
    };
    if json::jq_array_count(tilesheets_slice) != 3 {
        return false;
    }
    let subanim_types = ex_array_strings(subanim_types_slice);
    let misc_animations = ex_array_strings(misc_slice);
    let move_names_order = ex_array_strings(move_order_slice);

    let mut base_coords = json_build::jb_object_begin();
    let (coords_bank, coords_address) = match ex_symbol(manifest, "FrameBlockBaseCoords") {
        Some(found) => found,
        None => return false,
    };
    let mut index = 0usize;
    while index < base_coord_count {
        let y = rom::rom_byte(rom_data, coords_bank, coords_address + index * 2) as usize;
        let x = rom::rom_byte(rom_data, coords_bank, coords_address + index * 2 + 1) as usize;
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "x", &json_build::jb_number(x));
        json_build::jb_object_add(&mut entry, "y", &json_build::jb_number(y));
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add_index(&mut base_coords, index, &entry);
        index += 1;
    }
    json_build::jb_object_end(&mut base_coords);

    let mut frame_blocks = json_build::jb_object_begin();
    let (blocks_bank, blocks_address) = match ex_symbol(manifest, "FrameBlockPointers") {
        Some(found) => found,
        None => return false,
    };
    index = 0usize;
    while index < frame_block_count {
        let mut address =
            rom::rom_word(rom_data, blocks_bank, blocks_address + index * 2) as usize;
        let count = rom::rom_byte(rom_data, blocks_bank, address) as usize;
        address += 1;
        let mut entries = json_build::jb_array_begin();
        let mut row_index = 0usize;
        while row_index < count {
            let y = rom::rom_byte(rom_data, blocks_bank, address) as usize;
            let x = rom::rom_byte(rom_data, blocks_bank, address + 1) as usize;
            let tile = rom::rom_byte(rom_data, blocks_bank, address + 2) as usize;
            let attrs = rom::rom_byte(rom_data, blocks_bank, address + 3);
            let mut entry = json_build::jb_object_begin();
            json_build::jb_object_add(&mut entry, "y", &json_build::jb_number(y));
            json_build::jb_object_add(&mut entry, "x", &json_build::jb_number(x));
            json_build::jb_object_add(&mut entry, "tile", &json_build::jb_number(tile));
            json_build::jb_object_add(
                &mut entry,
                "xflip",
                &json_build::jb_boolean((attrs & 0x20) != 0),
            );
            json_build::jb_object_add(
                &mut entry,
                "yflip",
                &json_build::jb_boolean((attrs & 0x40) != 0),
            );
            if (attrs & 0x80) != 0 {
                json_build::jb_object_add(&mut entry, "prio", &json_build::jb_boolean(true));
            }
            if (attrs & 0x10) != 0 {
                json_build::jb_object_add(&mut entry, "pal1", &json_build::jb_boolean(true));
            }
            json_build::jb_object_end(&mut entry);
            json_build::jb_array_add(&mut entries, &entry);
            address += 4;
            row_index += 1;
        }
        json_build::jb_array_end(&mut entries);
        json_build::jb_object_add_index(&mut frame_blocks, index, &entries);
        index += 1;
    }
    json_build::jb_object_end(&mut frame_blocks);

    let mut subanims = json_build::jb_object_begin();
    let (subanim_bank, subanim_address) = match ex_symbol(manifest, "SubanimationPointers") {
        Some(found) => found,
        None => return false,
    };
    index = 0usize;
    while index < subanim_count {
        let mut address =
            rom::rom_word(rom_data, subanim_bank, subanim_address + index * 2) as usize;
        let packed = rom::rom_byte(rom_data, subanim_bank, address) as usize;
        let type_id = packed / 0x20;
        let count = packed % 0x20;
        if type_id >= subanim_types.len() {
            return false;
        }
        address += 1;
        let mut entries = json_build::jb_array_begin();
        let mut row_index = 0usize;
        while row_index < count {
            let block = rom::rom_byte(rom_data, subanim_bank, address) as usize;
            let coord = rom::rom_byte(rom_data, subanim_bank, address + 1) as usize;
            let mode = rom::rom_byte(rom_data, subanim_bank, address + 2) as usize;
            if block >= frame_block_count || coord >= base_coord_count {
                return false;
            }
            let mut entry = json_build::jb_object_begin();
            json_build::jb_object_add(&mut entry, "block", &json_build::jb_number(block));
            json_build::jb_object_add(&mut entry, "coord", &json_build::jb_number(coord));
            json_build::jb_object_add(&mut entry, "mode", &json_build::jb_number(mode));
            json_build::jb_object_end(&mut entry);
            json_build::jb_array_add(&mut entries, &entry);
            address += 3;
            row_index += 1;
        }
        json_build::jb_array_end(&mut entries);
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(
            &mut entry,
            "type",
            &json_build::jb_string(subanim_types[type_id].as_str()),
        );
        json_build::jb_object_add(&mut entry, "blocks", &entries);
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add_index(&mut subanims, index, &entry);
        index += 1;
    }
    json_build::jb_object_end(&mut subanims);

    let (tiles_bank, tiles_address) = match ex_symbol(manifest, "MoveAnimationTilesPointers") {
        Some(found) => found,
        None => return false,
    };
    let mut tile_counts = Vec::with_capacity(3);
    tile_counts.resize(3, 0usize);
    let mut tile_pointers = Vec::with_capacity(3);
    tile_pointers.resize(3, 0usize);
    let mut tile_paths = Vec::with_capacity(3);
    tile_paths.resize(3, String::new());
    let mut tile_widths = Vec::with_capacity(3);
    tile_widths.resize(3, 0usize);
    let mut tile_heights = Vec::with_capacity(3);
    tile_heights.resize(3, 0usize);
    let mut tile_sources = Vec::with_capacity(3);
    tile_sources.resize(3, String::new());
    index = 0usize;
    while index < 3 {
        let row_item = match json::jq_array_item(tilesheets_slice, index) {
            Some(found) => found,
            None => return false,
        };
        let spec = &tilesheets_slice[row_item.0..row_item.1];
        let row_address = tiles_address + index * 4;
        let count = rom::rom_byte(rom_data, tiles_bank, row_address) as usize;
        let low = rom::rom_byte(rom_data, tiles_bank, row_address + 1) as usize;
        let high = rom::rom_byte(rom_data, tiles_bank, row_address + 2) as usize;
        let padding = rom::rom_byte(rom_data, tiles_bank, row_address + 3);
        if padding != 0xff {
            return false;
        }
        let pointer = low + high * 0x100;
        let expected_name = if index == 0 {
            "MoveAnimationTiles0"
        } else if index == 1 {
            "MoveAnimationTiles1"
        } else {
            "MoveAnimationTiles2"
        };
        let (expected_bank, expected_address) = match ex_symbol(manifest, expected_name) {
            Some(found) => found,
            None => return false,
        };
        if expected_bank != tiles_bank || expected_address != pointer {
            return false;
        }
        tile_counts[index] = count;
        tile_pointers[index] = pointer;
        tile_paths[index] = match ex_string_member(spec, "path") {
            Some(found) => found,
            None => return false,
        };
        tile_widths[index] = match ex_number_member(spec, "width") {
            Some(found) => found,
            None => return false,
        };
        tile_heights[index] = match ex_number_member(spec, "height") {
            Some(found) => found,
            None => return false,
        };
        tile_sources[index] = match ex_string_member(spec, "source") {
            Some(found) => found,
            None => return false,
        };
        index += 1;
    }

    let mut payload_paths = Vec::with_capacity(3);
    payload_paths.resize(0, String::new());
    let mut payload_pointers = Vec::with_capacity(3);
    payload_pointers.resize(0, 0usize);
    let mut payload_tiles = Vec::with_capacity(3);
    payload_tiles.resize(0, 0usize);
    let mut payload_widths = Vec::with_capacity(3);
    payload_widths.resize(0, 0usize);
    let mut payload_heights = Vec::with_capacity(3);
    payload_heights.resize(0, 0usize);
    index = 0usize;
    while index < 3 {
        let mut found_at = payload_paths.len();
        let mut seen = false;
        let mut payload_index = 0usize;
        while payload_index < payload_paths.len() {
            if payload_paths[payload_index] == tile_paths[index] {
                found_at = payload_index;
                seen = true;
                break;
            }
            payload_index += 1;
        }
        if !seen {
            let at = payload_paths.len();
            payload_paths.resize(at + 1, String::new());
            payload_pointers.resize(at + 1, 0usize);
            payload_tiles.resize(at + 1, 0usize);
            payload_widths.resize(at + 1, 0usize);
            payload_heights.resize(at + 1, 0usize);
            payload_paths[at] = tile_paths[index].clone();
            payload_pointers[at] = tile_pointers[index];
            payload_tiles[at] = tile_counts[index];
            payload_widths[at] = tile_widths[index];
            payload_heights[at] = tile_heights[index];
        } else {
            if payload_pointers[found_at] != tile_pointers[index] {
                return false;
            }
            if tile_counts[index] > payload_tiles[found_at] {
                payload_tiles[found_at] = tile_counts[index];
            }
        }
        index += 1;
    }
    let mut payload_index = 0usize;
    while payload_index < payload_paths.len() {
        let byte_length = payload_widths[payload_index] * payload_heights[payload_index] / 4;
        let stored_length = payload_tiles[payload_index] * 16;
        if stored_length > byte_length {
            return false;
        }
        let mut raw = rom::rom_slice(
            rom_data,
            tiles_bank,
            payload_pointers[payload_index],
            stored_length,
        );
        while raw.len() < byte_length {
            let at = raw.len();
            raw.resize(at + 1, 0u8);
        }
        if !image::image_write_2bpp_transparent(
            save_grant,
            payload_paths[payload_index].as_str(),
            &raw,
            payload_widths[payload_index],
            payload_heights[payload_index],
        ) {
            return false;
        }
        payload_index += 1;
    }

    let mut tilesheets_json = json_build::jb_object_begin();
    index = 0usize;
    while index < 3 {
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(
            &mut entry,
            "path",
            &json_build::jb_string(tile_paths[index].as_str()),
        );
        json_build::jb_object_add(
            &mut entry,
            "width",
            &json_build::jb_number(tile_widths[index]),
        );
        json_build::jb_object_add(
            &mut entry,
            "height",
            &json_build::jb_number(tile_heights[index]),
        );
        json_build::jb_object_add(
            &mut entry,
            "tiles",
            &json_build::jb_number(tile_counts[index]),
        );
        json_build::jb_object_add(
            &mut entry,
            "source",
            &json_build::jb_string(tile_sources[index].as_str()),
        );
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add_index(&mut tilesheets_json, index, &entry);
        index += 1;
    }
    json_build::jb_object_end(&mut tilesheets_json);

    let mut move_names = move_names_order.clone();
    index = 0usize;
    while index < misc_animations.len() {
        let at = move_names.len();
        move_names.resize(at + 1, String::new());
        move_names[at] = misc_animations[index].clone();
        index += 1;
    }
    let (anim_bank, anim_address) = match ex_symbol(manifest, "AttackAnimationPointers") {
        Some(found) => found,
        None => return false,
    };
    let mut move_anims = json_build::jb_object_begin();
    index = 0usize;
    while index < move_names.len() {
        let name = move_names[index].clone();
        let mut address = rom::rom_word(rom_data, anim_bank, anim_address + index * 2) as usize;
        let mut sequence = json_build::jb_array_begin();
        let mut ended = false;
        let mut steps = 0usize;
        while steps < 256 {
            let first = rom::rom_byte(rom_data, anim_bank, address) as usize;
            if first == 0xff {
                ended = true;
                break;
            }
            let sound_id = rom::rom_byte(rom_data, anim_bank, address + 1) as usize;
            let mut row = json_build::jb_object_begin();
            if first >= first_special {
                let key = json_build::jb_number(first);
                let effect = match ex_member_field(special_slice, key.as_str()) {
                    Some(found) => json::jq_string_value(&special_slice[found.0..found.1]),
                    None => return false,
                };
                json_build::jb_object_add(
                    &mut row,
                    "effect",
                    &json_build::jb_string(effect.as_str()),
                );
                address += 2;
            } else {
                let subanim = rom::rom_byte(rom_data, anim_bank, address + 2) as usize;
                let delay = first % 0x40;
                let tileset = first / 0x40;
                if delay == 0 || subanim >= subanim_count || tileset >= 3 {
                    return false;
                }
                json_build::jb_object_add(&mut row, "subanim", &json_build::jb_number(subanim));
                json_build::jb_object_add(&mut row, "tileset", &json_build::jb_number(tileset));
                json_build::jb_object_add(&mut row, "delay", &json_build::jb_number(delay));
                address += 3;
            }
            if sound_id != 0xff {
                if sound_id >= move_names_order.len() {
                    return false;
                }
                json_build::jb_object_add(
                    &mut row,
                    "sound",
                    &json_build::jb_string(move_names_order[sound_id].as_str()),
                );
            }
            json_build::jb_object_end(&mut row);
            json_build::jb_array_add(&mut sequence, &row);
            steps += 1;
        }
        if !ended {
            return false;
        }
        json_build::jb_array_end(&mut sequence);
        let mut source = String::from("ROM:AttackAnimationPointers[");
        source.push_str(&json_build::jb_number(index));
        source.push(']');
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "seq", &sequence);
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut move_anims, name.as_str(), &entry);
        index += 1;
    }
    json_build::jb_object_end(&mut move_anims);

    let mut deltas = json_build::jb_object_begin();
    let (delta_bank, delta_address) = match ex_symbol(manifest, "FallingObjects_DeltaXs") {
        Some(found) => found,
        None => return false,
    };
    index = 0usize;
    while index < 64 {
        let value = rom::rom_byte(rom_data, delta_bank, delta_address + index) as usize;
        json_build::jb_object_add_index(&mut deltas, index, &json_build::jb_number(value));
        index += 1;
    }
    json_build::jb_object_end(&mut deltas);

    let routine_names = [
        "AnimationFlashScreen",
        "DoBlizzardSpecialEffects",
        "DoExplodeSpecialEffects",
        "DoRockSlideSpecialEffects",
        "FlashScreenEveryEightFrameBlocks",
        "FlashScreenEveryFourFrameBlocks",
    ];
    let mut routine_addresses = Vec::with_capacity(routine_names.len());
    routine_addresses.resize(routine_names.len(), 0usize);
    let mut routine_labels = Vec::with_capacity(routine_names.len());
    routine_labels.resize(routine_names.len(), String::new());
    index = 0usize;
    while index < routine_names.len() {
        let found = match ex_symbol(manifest, routine_names[index]) {
            Some(found) => found,
            None => return false,
        };
        routine_addresses[index] = found.1;
        routine_labels[index] = String::from(routine_names[index]);
        index += 1;
    }
    let (effect_bank, effect_address) = match ex_symbol(manifest, "AnimationIdSpecialEffects") {
        Some(found) => found,
        None => return false,
    };
    let mut id_effects = json_build::jb_object_begin();
    index = 0usize;
    let mut id_ended = false;
    while index < 64 {
        let at = effect_address + index * 3;
        let id = rom::rom_byte(rom_data, effect_bank, at) as usize;
        if id == 0xff {
            id_ended = true;
            break;
        }
        if id == 0 || id > move_names.len() {
            return false;
        }
        let name = move_names[id - 1].clone();
        let target = rom::rom_word(rom_data, effect_bank, at + 1) as usize;
        let mut routine_index = 0usize;
        while routine_index < routine_addresses.len() {
            if target == routine_addresses[routine_index] {
                json_build::jb_object_add(
                    &mut id_effects,
                    name.as_str(),
                    &json_build::jb_string(routine_labels[routine_index].as_str()),
                );
                break;
            }
            routine_index += 1;
        }
        index += 1;
    }
    if !id_ended {
        return false;
    }
    json_build::jb_object_end(&mut id_effects);

    let mut out_table = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out_table, "tilesheets", &tilesheets_json);
    json_build::jb_object_add(&mut out_table, "baseCoords", &base_coords);
    json_build::jb_object_add(&mut out_table, "frameBlocks", &frame_blocks);
    json_build::jb_object_add(&mut out_table, "subanims", &subanims);
    json_build::jb_object_add(&mut out_table, "moveAnims", &move_anims);
    json_build::jb_object_add(&mut out_table, "fallingDeltaXs", &deltas);
    json_build::jb_object_add(&mut out_table, "idEffects", &id_effects);
    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(
        save_grant,
        "data/generated/battle_anims.lua",
        lua_text.as_bytes(),
    )
}

fn ex_bcd(raw: &[u8]) -> usize {
    let mut value = 0usize;
    let mut index = 0usize;
    while index < raw.len() {
        value = value * 100 + (raw[index] as usize / 16) * 10 + (raw[index] as usize % 16);
        index += 1;
    }
    value
}

fn ex_nybbles(raw: &[u8], count: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(raw.len() * 2);
    out.resize(0, 0usize);
    let mut index = 0usize;
    while index < raw.len() {
        let at = out.len();
        out.resize(at + 1, 0usize);
        out[at] = (raw[index] as usize) / 16;
        let at = out.len();
        out.resize(at + 1, 0usize);
        out[at] = (raw[index] as usize) % 16;
        index += 1;
    }
    while out.len() > count {
        out.pop();
    }
    out
}

fn ex_number_padded2(value: usize) -> String {
    let mut out = String::new();
    if value < 10 {
        out.push('0');
    }
    out.push_str(&json_build::jb_number(value));
    out
}

fn ex_extract_items(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let order_slice = match ex_member_field(manifest, "items") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let charmap_slice = match ex_member_field(manifest, "charmap") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let hms_slice = match ex_member_field(manifest, "hms") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let tms_slice = match ex_member_field(manifest, "tms") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let num_items = match ex_number_member(manifest, "numItems") {
        Some(found) => found,
        None => return false,
    };
    let (names_bank, mut names_address) = match ex_symbol(manifest, "ItemNames") {
        Some(found) => found,
        None => return false,
    };
    let (prices_bank, prices_address) = match ex_symbol(manifest, "ItemPrices") {
        Some(found) => found,
        None => return false,
    };
    let (flags_bank, flags_address) = match ex_symbol(manifest, "KeyItemFlags") {
        Some(found) => found,
        None => return false,
    };
    let (tm_bank, tm_address) = match ex_symbol(manifest, "TechnicalMachinePrices") {
        Some(found) => found,
        None => return false,
    };
    let order = ex_array_strings(order_slice);
    let hms = ex_array_strings(hms_slice);
    let tms = ex_array_strings(tms_slice);
    let mut decoded_names = Vec::with_capacity(order.len());
    decoded_names.resize(order.len(), String::new());
    let mut index = 0usize;
    while index < order.len() {
        let decoded = match ex_read_string(
            rom_data,
            names_bank,
            names_address,
            charmap_slice,
            0x50,
            32,
        ) {
            Some(found) => found,
            None => return false,
        };
        decoded_names[index] = decoded.0;
        names_address += decoded.1;
        index += 1;
    }
    let flag_bytes = rom::rom_slice(rom_data, flags_bank, flags_address, (num_items + 7) / 8);

    let mut out_table = json_build::jb_object_begin();
    index = 0usize;
    while index < order.len() {
        let item_id = order[index].clone();
        let price_raw = rom::rom_slice(rom_data, prices_bank, prices_address + index * 3, 3);
        let mut source = String::from("ROM:ItemNames[");
        source.push_str(&json_build::jb_number(index + 1));
        source.push(']');
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(item_id.as_str()));
        json_build::jb_object_add(&mut entry, "index", &json_build::jb_number(index + 1));
        json_build::jb_object_add(
            &mut entry,
            "name",
            &json_build::jb_string(decoded_names[index].as_str()),
        );
        json_build::jb_object_add(&mut entry, "price", &json_build::jb_number(ex_bcd(&price_raw)));
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        if index < num_items {
            let flag_index = index / 8;
            let flag_bit = index % 8;
            if flag_index < flag_bytes.len()
                && (flag_bytes[flag_index] & (1u8 << flag_bit)) != 0
            {
                json_build::jb_object_add(&mut entry, "keyItem", &json_build::jb_boolean(true));
            }
        }
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, item_id.as_str(), &entry);
        index += 1;
    }

    index = 0usize;
    while index < hms.len() {
        let move_name = hms[index].clone();
        let mut item_id = String::from("HM_");
        item_id.push_str(move_name.as_str());
        let mut name = String::from("HM");
        name.push_str(ex_number_padded2(index + 1).as_str());
        let mut machine = json_build::jb_object_begin();
        json_build::jb_object_add(&mut machine, "kind", &json_build::jb_string("HM"));
        json_build::jb_object_add(&mut machine, "number", &json_build::jb_number(index + 1));
        json_build::jb_object_add(&mut machine, "move", &json_build::jb_string(move_name.as_str()));
        json_build::jb_object_end(&mut machine);
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(item_id.as_str()));
        json_build::jb_object_add(&mut entry, "machine", &machine);
        json_build::jb_object_add(&mut entry, "name", &json_build::jb_string(name.as_str()));
        json_build::jb_object_add(&mut entry, "price", &json_build::jb_number(0));
        json_build::jb_object_add(
            &mut entry,
            "source",
            &json_build::jb_string("ROM metadata manifest (HM mapping)"),
        );
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, item_id.as_str(), &entry);
        index += 1;
    }

    let tm_raw = rom::rom_slice(rom_data, tm_bank, tm_address, (tms.len() + 1) / 2);
    let tm_prices = ex_nybbles(&tm_raw, tms.len());
    index = 0usize;
    while index < tms.len() {
        let move_name = tms[index].clone();
        let mut item_id = String::from("TM_");
        item_id.push_str(move_name.as_str());
        let mut name = String::from("TM");
        name.push_str(ex_number_padded2(index + 1).as_str());
        let mut machine = json_build::jb_object_begin();
        json_build::jb_object_add(&mut machine, "kind", &json_build::jb_string("TM"));
        json_build::jb_object_add(&mut machine, "number", &json_build::jb_number(index + 1));
        json_build::jb_object_add(&mut machine, "move", &json_build::jb_string(move_name.as_str()));
        json_build::jb_object_end(&mut machine);
        let mut source = String::from("ROM:TechnicalMachinePrices[");
        source.push_str(&json_build::jb_number(index + 1));
        source.push(']');
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(item_id.as_str()));
        json_build::jb_object_add(&mut entry, "machine", &machine);
        json_build::jb_object_add(&mut entry, "name", &json_build::jb_string(name.as_str()));
        json_build::jb_object_add(
            &mut entry,
            "price",
            &json_build::jb_number(tm_prices[index] * 1000),
        );
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, item_id.as_str(), &entry);
        index += 1;
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/items.lua", lua_text.as_bytes())
}

fn ex_extract_type_chart(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let labels_slice = match ex_member_field(manifest, "typeNameLabels") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let charmap_slice = match ex_member_field(manifest, "charmap") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let (effects_bank, mut effects_address) = match ex_symbol(manifest, "TypeEffects") {
        Some(found) => found,
        None => return false,
    };
    let mut matchups = json_build::jb_array_begin();
    loop {
        let first = rom::rom_byte(rom_data, effects_bank, effects_address);
        if first == 0xff {
            break;
        }
        let second = rom::rom_byte(rom_data, effects_bank, effects_address + 1) as usize;
        let multiplier = rom::rom_byte(rom_data, effects_bank, effects_address + 2) as usize;
        let attacker = ex_type_name(constants, first as usize);
        let defender = ex_type_name(constants, second);
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(
            &mut entry,
            "attacker",
            &json_build::jb_string(attacker.as_str()),
        );
        json_build::jb_object_add(
            &mut entry,
            "defender",
            &json_build::jb_string(defender.as_str()),
        );
        json_build::jb_object_add(
            &mut entry,
            "multiplier",
            &json_build::jb_number(multiplier),
        );
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut matchups, &entry);
        effects_address += 3;
    }
    json_build::jb_array_end(&mut matchups);

    let labels = ex_array_strings(labels_slice);
    let mut names = json_build::jb_array_begin();
    let mut seen_locations = Vec::with_capacity(labels.len());
    seen_locations.resize(0, String::new());
    let mut index = 0usize;
    while index < labels.len() {
        let (bank, address) = match ex_symbol(manifest, labels[index].as_str()) {
            Some(found) => found,
            None => return false,
        };
        let mut location = json_build::jb_number(bank);
        location.push(':');
        location.push_str(&json_build::jb_number(address));
        let mut seen = false;
        let mut seen_index = 0usize;
        while seen_index < seen_locations.len() {
            if seen_locations[seen_index] == location {
                seen = true;
                break;
            }
            seen_index += 1;
        }
        if !seen {
            let at = seen_locations.len();
            seen_locations.resize(at + 1, String::new());
            seen_locations[at] = location;
            let decoded = match ex_read_string(
                rom_data,
                bank,
                address,
                charmap_slice,
                0x50,
                16,
            ) {
                Some(found) => found,
                None => return false,
            };
            json_build::jb_array_add(&mut names, &json_build::jb_string(decoded.0.as_str()));
        }
        index += 1;
    }
    json_build::jb_array_end(&mut names);

    let mut out_table = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out_table, "matchups", &matchups);
    json_build::jb_object_add(&mut out_table, "names", &names);
    json_build::jb_object_add(
        &mut out_table,
        "source",
        &json_build::jb_string("ROM:TypeEffects + TypeNames"),
    );
    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(
        save_grant,
        "data/generated/type_chart.lua",
        lua_text.as_bytes(),
    )
}

fn ex_hex_upper(value: usize) -> String {
    let digits = b"0123456789ABCDEF";
    let mut reversed = [0u8; 16];
    let mut count = 0usize;
    let mut remaining = value;
    while remaining > 0 && count < reversed.len() {
        reversed[count] = digits[remaining % 16];
        remaining /= 16;
        count += 1;
    }
    if count == 0 {
        reversed[0] = b'0';
        count = 1;
    }
    let mut out = String::new();
    let mut index = count;
    while index > 0 {
        index -= 1;
        let mut buffer = [0u8; 4];
        out.push_str((reversed[index] as char).encode_utf8(&mut buffer));
    }
    out
}

fn ex_read_palette_table(
    manifest: &[u8],
    rom_data: &[u8],
    symbol_name: &str,
    order: &[String],
) -> Option<String> {
    let (bank, address) = ex_symbol(manifest, symbol_name)?;
    let mut out = json_build::jb_object_begin();
    let mut index = 0usize;
    while index < order.len() {
        let mut colors = json_build::jb_array_begin();
        let mut color = 0usize;
        while color < 4 {
            let value = rom::rom_word(rom_data, bank, address + index * 8 + color * 2) as usize;
            let red = ex_round_ratio((value & 0x1f) * 255, 31);
            let green = ex_round_ratio(((value >> 5) & 0x1f) * 255, 31);
            let blue = ex_round_ratio(((value >> 10) & 0x1f) * 255, 31);
            let mut entry = json_build::jb_array_begin();
            json_build::jb_array_add(&mut entry, &json_build::jb_number(red));
            json_build::jb_array_add(&mut entry, &json_build::jb_number(green));
            json_build::jb_array_add(&mut entry, &json_build::jb_number(blue));
            json_build::jb_array_end(&mut entry);
            json_build::jb_array_add(&mut colors, &entry);
            color += 1;
        }
        json_build::jb_array_end(&mut colors);
        json_build::jb_object_add(&mut out, order[index].as_str(), &colors);
        index += 1;
    }
    json_build::jb_object_end(&mut out);
    Some(out)
}

fn ex_extract_palettes(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let palette_order_slice = match ex_member_field(manifest, "paletteOrder") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let dex_order_slice = match ex_member_field(manifest, "dexOrder") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order = ex_array_strings(palette_order_slice);
    let dex_order = ex_array_strings(dex_order_slice);
    let palettes = match ex_read_palette_table(manifest, rom_data, "SuperPalettes", &order) {
        Some(found) => found,
        None => return false,
    };
    let (monster_bank, monster_address) = match ex_symbol(manifest, "MonsterPalettes") {
        Some(found) => found,
        None => return false,
    };
    let mut pokemon = json_build::jb_object_begin();
    let mut index = 0usize;
    while index < dex_order.len() {
        let palette_id =
            rom::rom_byte(rom_data, monster_bank, monster_address + index + 1) as usize;
        if palette_id >= order.len() {
            return false;
        }
        json_build::jb_object_add(
            &mut pokemon,
            dex_order[index].as_str(),
            &json_build::jb_string(order[palette_id].as_str()),
        );
        index += 1;
    }
    json_build::jb_object_end(&mut pokemon);

    let mut source = String::from("ROM:SuperPalettes + MonsterPalettes");
    let mut out_table = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out_table, "palettes", &palettes);
    json_build::jb_object_add(
        &mut out_table,
        "order",
        &json_build::jb_array_of_strings(&order),
    );
    json_build::jb_object_add(&mut out_table, "pokemon", &pokemon);
    if ex_symbol(manifest, "CGBBasePalettes").is_some() {
        let cgb_base = match ex_read_palette_table(manifest, rom_data, "CGBBasePalettes", &order) {
            Some(found) => found,
            None => return false,
        };
        json_build::jb_object_add(&mut out_table, "cgbBase", &cgb_base);
        source.push_str(" + CGBBasePalettes");
    }
    json_build::jb_object_add(&mut out_table, "source", &json_build::jb_string(source.as_str()));
    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(
        save_grant,
        "data/generated/palettes.lua",
        lua_text.as_bytes(),
    )
}

fn ex_extract_icons(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let dex_order_slice = match ex_member_field(manifest, "dexOrder") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let icon_order_slice = match ex_member_field(manifest, "iconOrder") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let dex_order = ex_array_strings(dex_order_slice);
    let icon_order = ex_array_strings(icon_order_slice);
    let (icon_bank, icon_address) = match ex_symbol(manifest, "MonPartyData") {
        Some(found) => found,
        None => return false,
    };
    let packed = rom::rom_slice(rom_data, icon_bank, icon_address, (dex_order.len() + 1) / 2);
    let values = ex_nybbles(&packed, dex_order.len());
    let mut by_dex = json_build::jb_array_begin();
    let mut index = 0usize;
    while index < values.len() {
        let icon_name = if values[index] < icon_order.len() {
            icon_order[values[index]].clone()
        } else {
            let mut fallback = String::from("ICON_");
            fallback.push_str(ex_hex_upper(values[index]).as_str());
            fallback
        };
        json_build::jb_array_add(&mut by_dex, &json_build::jb_string(icon_name.as_str()));
        index += 1;
    }
    json_build::jb_array_end(&mut by_dex);

    let frame_names = ["bug", "plant", "snake", "quadruped"];
    let frame_first = [
        "BugIconFrame1",
        "PlantIconFrame1",
        "SnakeIconFrame1",
        "QuadrupedIconFrame1",
    ];
    let frame_second = [
        "BugIconFrame2",
        "PlantIconFrame2",
        "SnakeIconFrame2",
        "QuadrupedIconFrame2",
    ];
    index = 0usize;
    while index < frame_names.len() {
        let (first_bank, first_address) = match ex_symbol(manifest, frame_first[index]) {
            Some(found) => found,
            None => return false,
        };
        let (second_bank, second_address) = match ex_symbol(manifest, frame_second[index]) {
            Some(found) => found,
            None => return false,
        };
        let mut raw = rom::rom_slice(rom_data, first_bank, first_address, 32);
        let second_raw = rom::rom_slice(rom_data, second_bank, second_address, 32);
        let mut raw_index = 0usize;
        while raw_index < second_raw.len() {
            let at = raw.len();
            raw.resize(at + 1, 0u8);
            raw[at] = second_raw[raw_index];
            raw_index += 1;
        }
        let half = image::image_decode_2bpp(&raw, 8, 32, true);
        let mut target = image::image_blank_rgba(16, 32, 255, 255, 255, 0);
        let mut frame = 0usize;
        while frame < 2 {
            image::image_blit(
                &mut target,
                16,
                &half,
                8,
                0,
                frame * 16,
                0,
                frame * 16,
                8,
                16,
                false,
            );
            image::image_blit(
                &mut target,
                16,
                &half,
                8,
                8,
                frame * 16,
                0,
                frame * 16,
                8,
                16,
                true,
            );
            frame += 1;
        }
        let mut path = String::from("assets/generated/icons/");
        path.push_str(frame_names[index]);
        path.push_str(".png");
        if !image::image_write_pixels(save_grant, path.as_str(), &target, 16, 32) {
            return false;
        }
        index += 1;
    }

    let mut icons = json_build::jb_object_begin();
    json_build::jb_object_add(
        &mut icons,
        "MON",
        &json_build::jb_string("assets/generated/sprites/monster.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "BALL",
        &json_build::jb_string("assets/generated/sprites/poke_ball.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "HELIX",
        &json_build::jb_string("assets/generated/sprites/fossil.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "FAIRY",
        &json_build::jb_string("assets/generated/sprites/fairy.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "BIRD",
        &json_build::jb_string("assets/generated/sprites/bird.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "WATER",
        &json_build::jb_string("assets/generated/sprites/seel.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "BUG",
        &json_build::jb_string("assets/generated/icons/bug.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "GRASS",
        &json_build::jb_string("assets/generated/icons/plant.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "SNAKE",
        &json_build::jb_string("assets/generated/icons/snake.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "QUADRUPED",
        &json_build::jb_string("assets/generated/icons/quadruped.png"),
    );
    json_build::jb_object_add(
        &mut icons,
        "PIKACHU",
        &json_build::jb_string("assets/generated/sprites/pikachu.png"),
    );
    json_build::jb_object_end(&mut icons);

    let mut out_table = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out_table, "byDex", &by_dex);
    json_build::jb_object_add(&mut out_table, "icons", &icons);
    json_build::jb_object_add(
        &mut out_table,
        "source",
        &json_build::jb_string("ROM:MonPartyData"),
    );
    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/icons.lua", lua_text.as_bytes())
}

fn ex_array_string_at(bytes: &[u8], index: usize) -> Option<String> {
    let item = json::jq_array_item(bytes, index)?;
    Some(json::jq_string_value(&bytes[item.0..item.1]))
}

fn ex_array_number_at(bytes: &[u8], index: usize) -> Option<usize> {
    let item = json::jq_array_item(bytes, index)?;
    Some(json::jq_number(&bytes[item.0..item.1]) as usize)
}

fn ex_starts_with(value: &str, prefix: &str) -> bool {
    let value_bytes = value.as_bytes();
    let prefix_bytes = prefix.as_bytes();
    if prefix_bytes.len() > value_bytes.len() {
        return false;
    }
    let mut index = 0usize;
    while index < prefix_bytes.len() {
        if value_bytes[index] != prefix_bytes[index] {
            return false;
        }
        index += 1;
    }
    true
}

fn ex_hex_padded(value: usize, width: usize) -> String {
    let digits = b"0123456789ABCDEF";
    let mut reversed = [0u8; 16];
    let mut count = 0usize;
    let mut remaining = value;
    while remaining > 0 && count < reversed.len() {
        reversed[count] = digits[remaining % 16];
        remaining /= 16;
        count += 1;
    }
    while count < width && count < reversed.len() {
        reversed[count] = b'0';
        count += 1;
    }
    let mut out = String::new();
    let mut index = count;
    while index > 0 {
        index -= 1;
        let mut buffer = [0u8; 4];
        out.push_str((reversed[index] as char).encode_utf8(&mut buffer));
    }
    out
}

fn ex_decode_text(raw: &[u8], charmap: &[u8], stop: u8) -> String {
    let mut out = String::new();
    let mut index = 0usize;
    while index < raw.len() {
        let value = raw[index];
        if value == stop {
            break;
        }
        out.push_str(ex_charmap_value(charmap, value).as_str());
        index += 1;
    }
    out
}

fn ex_species_name(manifest: &[u8], value: usize) -> String {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return ex_hex("SPECIES", value),
    };
    let order = match ex_member_field(constants, "speciesOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return ex_hex("SPECIES", value),
    };
    if value == 0 || value > json::jq_array_count(order) {
        return ex_hex("SPECIES", value);
    }
    match ex_array_string_at(order, value - 1) {
        Some(found) => found,
        None => ex_hex("SPECIES", value),
    }
}

fn ex_item_name(manifest: &[u8], value: usize) -> String {
    let order = match ex_member_field(manifest, "items") {
        Some(found) => &manifest[found.0..found.1],
        None => return ex_hex("ITEM", value),
    };
    if value == 0 || value > json::jq_array_count(order) {
        return ex_hex("ITEM", value);
    }
    match ex_array_string_at(order, value - 1) {
        Some(found) => found,
        None => ex_hex("ITEM", value),
    }
}

fn ex_move_name(manifest: &[u8], value: usize) -> Option<String> {
    if value == 0 {
        return None;
    }
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return Some(ex_hex("MOVE", value)),
    };
    let order = match ex_member_field(constants, "moveOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return Some(ex_hex("MOVE", value)),
    };
    if value > json::jq_array_count(order) {
        return Some(ex_hex("MOVE", value));
    }
    Some(match ex_array_string_at(order, value - 1) {
        Some(found) => found,
        None => ex_hex("MOVE", value),
    })
}

fn ex_dex_number(manifest: &[u8], species: &str) -> Option<usize> {
    let order_slice = ex_member_field(manifest, "dexOrder")?;
    let order = &manifest[order_slice.0..order_slice.1];
    let count = json::jq_array_count(order);
    let mut index = 0usize;
    while index < count {
        if let Some(found) = ex_array_string_at(order, index) {
            if found == species {
                return Some(index + 1);
            }
        }
        index += 1;
    }
    None
}

fn ex_write_compressed_pic(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
    label: &str,
    relative: &str,
) -> Option<usize> {
    let (bank, address) = ex_symbol(manifest, label)?;
    if address >= 0x8000 {
        return None;
    }
    let compressed = rom::rom_slice(rom_data, bank, address, 0x8000 - address);
    let (raw, width) = rom::rom_decompress_pic(&compressed)?;
    let side = width * 8;
    let mut pixels = image::image_decode_2bpp(&raw, side, side, false);
    image::image_matte_color0(&mut pixels, side, side);
    let mut path = String::from("assets/generated/");
    path.push_str(relative);
    if !image::image_write_pixels(save_grant, path.as_str(), &pixels, side, side) {
        return None;
    }
    Some(width)
}

fn ex_decode_evolutions_and_moves(
    manifest: &[u8],
    rom_data: &[u8],
    index: usize,
) -> Option<(String, String)> {
    let (bank, table_address) = ex_symbol(manifest, "EvosMovesPointerTable")?;
    let mut address = rom::rom_word(rom_data, bank, table_address + (index - 1) * 2) as usize;
    let mut evolutions = json_build::jb_array_begin();
    loop {
        let method = rom::rom_byte(rom_data, bank, address);
        address += 1;
        if method == 0 {
            break;
        }
        let mut entry = json_build::jb_object_begin();
        if method == 1 {
            let level = rom::rom_byte(rom_data, bank, address) as usize;
            let species = ex_species_name(
                manifest,
                rom::rom_byte(rom_data, bank, address + 1) as usize,
            );
            json_build::jb_object_add(&mut entry, "method", &json_build::jb_string("LEVEL"));
            json_build::jb_object_add(&mut entry, "level", &json_build::jb_number(level));
            json_build::jb_object_add(
                &mut entry,
                "species",
                &json_build::jb_string(species.as_str()),
            );
            address += 2;
        } else if method == 2 {
            let item = ex_item_name(manifest, rom::rom_byte(rom_data, bank, address) as usize);
            let level = rom::rom_byte(rom_data, bank, address + 1) as usize;
            let species = ex_species_name(
                manifest,
                rom::rom_byte(rom_data, bank, address + 2) as usize,
            );
            json_build::jb_object_add(&mut entry, "method", &json_build::jb_string("ITEM"));
            json_build::jb_object_add(&mut entry, "item", &json_build::jb_string(item.as_str()));
            json_build::jb_object_add(&mut entry, "level", &json_build::jb_number(level));
            json_build::jb_object_add(
                &mut entry,
                "species",
                &json_build::jb_string(species.as_str()),
            );
            address += 3;
        } else if method == 3 {
            let level = rom::rom_byte(rom_data, bank, address) as usize;
            let species = ex_species_name(
                manifest,
                rom::rom_byte(rom_data, bank, address + 1) as usize,
            );
            json_build::jb_object_add(&mut entry, "method", &json_build::jb_string("TRADE"));
            json_build::jb_object_add(&mut entry, "level", &json_build::jb_number(level));
            json_build::jb_object_add(
                &mut entry,
                "species",
                &json_build::jb_string(species.as_str()),
            );
            address += 2;
        } else {
            return None;
        }
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut evolutions, &entry);
    }
    json_build::jb_array_end(&mut evolutions);

    let mut learnset = json_build::jb_array_begin();
    loop {
        let level = rom::rom_byte(rom_data, bank, address) as usize;
        address += 1;
        if level == 0 {
            break;
        }
        let move_value = rom::rom_byte(rom_data, bank, address) as usize;
        address += 1;
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "level", &json_build::jb_number(level));
        if let Some(move_name) = ex_move_name(manifest, move_value) {
            json_build::jb_object_add(
                &mut entry,
                "move",
                &json_build::jb_string(move_name.as_str()),
            );
        }
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut learnset, &entry);
    }
    json_build::jb_array_end(&mut learnset);
    Some((evolutions, learnset))
}

fn ex_dex_entry(manifest: &[u8], rom_data: &[u8], index: usize, species: &str) -> Option<String> {
    let (bank, table_address) = ex_symbol(manifest, "PokedexEntryPointers")?;
    let mut address = rom::rom_word(rom_data, bank, table_address + (index - 1) * 2) as usize;
    let charmap = match ex_member_field(manifest, "charmap") {
        Some(found) => &manifest[found.0..found.1],
        None => return None,
    };
    let kind = ex_read_string(rom_data, bank, address, charmap, 0x50, 32)?;
    address += kind.1;
    let height_ft = rom::rom_byte(rom_data, bank, address) as usize;
    let height_in = rom::rom_byte(rom_data, bank, address + 1) as usize;
    let weight = rom::rom_word(rom_data, bank, address + 2);
    address += 4;
    if rom::rom_byte(rom_data, bank, address) != 0x17 {
        return None;
    }
    let text_address = rom::rom_word(rom_data, bank, address + 1);
    let text_bank = rom::rom_byte(rom_data, bank, address + 3) as usize;
    let text_label = match ex_member_field(manifest, "dexEntryLabels") {
        Some(labels_range) => {
            let labels = &manifest[labels_range.0..labels_range.1];
            match ex_member_field(labels, species) {
                Some(found) => json::jq_string_value(&labels[found.0..found.1]),
                None => {
                    let mut fallback = String::from("_DexEntry_");
                    fallback.push_str(ex_hex_padded(text_bank, 2).as_str());
                    fallback.push('_');
                    fallback.push_str(ex_hex_padded(text_address, 4).as_str());
                    fallback
                }
            }
        }
        None => {
            let mut fallback = String::from("_DexEntry_");
            fallback.push_str(ex_hex_padded(text_bank, 2).as_str());
            fallback.push('_');
            fallback.push_str(ex_hex_padded(text_address, 4).as_str());
            fallback
        }
    };
    let mut out = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out, "kind", &json_build::jb_string(kind.0.as_str()));
    json_build::jb_object_add(&mut out, "heightFt", &json_build::jb_number(height_ft));
    json_build::jb_object_add(&mut out, "heightIn", &json_build::jb_number(height_in));
    json_build::jb_object_add(&mut out, "weight", &json_build::jb_number(weight));
    json_build::jb_object_add(&mut out, "text", &json_build::jb_string(text_label.as_str()));
    json_build::jb_object_end(&mut out);
    Some(out)
}

fn ex_extract_pokemon(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let species_slice = match ex_member_field(constants, "speciesOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let charmap_slice = match ex_member_field(manifest, "charmap") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let growth_slice = match ex_member_field(manifest, "growthRates") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let tmhm_slice = match ex_member_field(manifest, "tmhmMoves") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let assets_slice = match ex_member_field(manifest, "pokemonAssets") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let (names_bank, names_address) = match ex_symbol(manifest, "MonsterNames") {
        Some(found) => found,
        None => return false,
    };
    let (stats_bank, stats_address) = match ex_symbol(manifest, "BaseStats") {
        Some(found) => found,
        None => return false,
    };
    let mew_stats_symbol = ex_symbol(manifest, "MewBaseStats");

    let species_count = json::jq_array_count(species_slice);
    let mut decoded_names = Vec::with_capacity(species_count);
    decoded_names.resize(species_count, String::new());
    let mut index = 0usize;
    while index < species_count {
        let raw = rom::rom_slice(rom_data, names_bank, names_address + index * 10, 10);
        decoded_names[index] = ex_decode_text(&raw, charmap_slice, 0x50);
        index += 1;
    }

    let mut out_table = json_build::jb_object_begin();
    let mut written_front = Vec::with_capacity(species_count);
    written_front.resize(0, String::new());
    let mut written_back = Vec::with_capacity(species_count);
    written_back.resize(0, String::new());
    index = 0usize;
    while index < species_count {
        let species = match ex_array_string_at(species_slice, index) {
            Some(found) => found,
            None => return false,
        };
        let skip = ex_starts_with(species.as_str(), "MISSINGNO")
            || ex_starts_with(species.as_str(), "UNUSED")
            || ex_starts_with(species.as_str(), "FOSSIL_")
            || ex_starts_with(species.as_str(), "MON_GHOST");
        if skip {
            index += 1;
            continue;
        }
        let dex = match ex_dex_number(manifest, species.as_str()) {
            Some(found) => found,
            None => return false,
        };
        let use_mew_stats = species == "MEW" && mew_stats_symbol.is_some();
        let row = if use_mew_stats {
            let (mew_bank, mew_address) = match mew_stats_symbol {
                Some(found) => found,
                None => return false,
            };
            rom::rom_slice(rom_data, mew_bank, mew_address, 28)
        } else {
            rom::rom_slice(rom_data, stats_bank, stats_address + (dex - 1) * 28, 28)
        };
        if row[0] as usize != dex {
            return false;
        }

        let mut level1_moves = json_build::jb_array_begin();
        let mut position = 15usize;
        while position < 19 {
            let move_value = row[position] as usize;
            if move_value != 0 {
                match ex_move_name(manifest, move_value) {
                    Some(move_name) => {
                        json_build::jb_array_add(
                            &mut level1_moves,
                            &json_build::jb_string(move_name.as_str()),
                        );
                    }
                    None => return false,
                }
            }
            position += 1;
        }
        json_build::jb_array_end(&mut level1_moves);

        let tmhm_count = json::jq_array_count(tmhm_slice);
        let mut tmhm = json_build::jb_array_begin();
        let mut move_index = 0usize;
        while move_index < tmhm_count {
            let flags = row[20 + move_index / 8];
            if (flags & (1u8 << (move_index % 8))) != 0 {
                match ex_array_string_at(tmhm_slice, move_index) {
                    Some(move_name) => {
                        json_build::jb_array_add(
                            &mut tmhm,
                            &json_build::jb_string(move_name.as_str()),
                        );
                    }
                    None => return false,
                }
            }
            move_index += 1;
        }
        json_build::jb_array_end(&mut tmhm);

        let (evolutions, learnset) = match ex_decode_evolutions_and_moves(manifest, rom_data, index + 1)
        {
            Some(found) => found,
            None => return false,
        };
        let asset_range = match ex_member_field(assets_slice, species.as_str()) {
            Some(found) => found,
            None => return false,
        };
        let asset = &assets_slice[asset_range.0..asset_range.1];
        let front = ex_string_member(asset, "front");
        let back = ex_string_member(asset, "back");
        if let Some(front_name) = front.clone() {
            let mut already = false;
            let mut written_index = 0usize;
            while written_index < written_front.len() {
                if written_front[written_index] == front_name {
                    already = true;
                    break;
                }
                written_index += 1;
            }
            if !already {
                let label = match ex_string_member(asset, "frontLabel") {
                    Some(found) => found,
                    None => return false,
                };
                let mut relative = String::from("battle/front/");
                relative.push_str(front_name.as_str());
                relative.push_str(".png");
                let size = match ex_write_compressed_pic(
                    save_grant,
                    manifest,
                    rom_data,
                    label.as_str(),
                    relative.as_str(),
                ) {
                    Some(found) => found,
                    None => return false,
                };
                if size != row[10] as usize / 16 {
                    return false;
                }
                let at = written_front.len();
                written_front.resize(at + 1, String::new());
                written_front[at] = front_name.clone();
            }
        }
        if let Some(back_name) = back.clone() {
            let mut already = false;
            let mut written_index = 0usize;
            while written_index < written_back.len() {
                if written_back[written_index] == back_name {
                    already = true;
                    break;
                }
                written_index += 1;
            }
            if !already {
                let label = match ex_string_member(asset, "backLabel") {
                    Some(found) => found,
                    None => return false,
                };
                let mut relative = String::from("battle/back/");
                relative.push_str(back_name.as_str());
                relative.push_str(".png");
                if ex_write_compressed_pic(
                    save_grant,
                    manifest,
                    rom_data,
                    label.as_str(),
                    relative.as_str(),
                )
                .is_none()
                {
                    return false;
                }
                let at = written_back.len();
                written_back.resize(at + 1, String::new());
                written_back[at] = back_name.clone();
            }
        }

        let first_type = ex_type_name(constants, row[6] as usize);
        let second_type = ex_type_name(constants, row[7] as usize);
        let mut species_types = json_build::jb_array_begin();
        json_build::jb_array_add(&mut species_types, &json_build::jb_string(first_type.as_str()));
        if second_type != first_type {
            json_build::jb_array_add(
                &mut species_types,
                &json_build::jb_string(second_type.as_str()),
            );
        }
        json_build::jb_array_end(&mut species_types);

        let mut base_stats = json_build::jb_object_begin();
        json_build::jb_object_add(&mut base_stats, "hp", &json_build::jb_number(row[1] as usize));
        json_build::jb_object_add(
            &mut base_stats,
            "attack",
            &json_build::jb_number(row[2] as usize),
        );
        json_build::jb_object_add(
            &mut base_stats,
            "defense",
            &json_build::jb_number(row[3] as usize),
        );
        json_build::jb_object_add(
            &mut base_stats,
            "speed",
            &json_build::jb_number(row[4] as usize),
        );
        json_build::jb_object_add(
            &mut base_stats,
            "special",
            &json_build::jb_number(row[5] as usize),
        );
        json_build::jb_object_end(&mut base_stats);

        let growth_index = row[19] as usize;
        let growth_rate = match ex_array_string_at(growth_slice, growth_index) {
            Some(found) => found,
            None => return false,
        };
        let dex_entry = match ex_dex_entry(manifest, rom_data, index + 1, species.as_str()) {
            Some(found) => found,
            None => return false,
        };
        let mut source = String::from("ROM:BaseStats[");
        source.push_str(&json_build::jb_number(dex));
        source.push(']');

        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(species.as_str()));
        json_build::jb_object_add(&mut entry, "index", &json_build::jb_number(index + 1));
        json_build::jb_object_add(&mut entry, "dex", &json_build::jb_number(dex));
        json_build::jb_object_add(
            &mut entry,
            "name",
            &json_build::jb_string(decoded_names[index].as_str()),
        );
        json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
        json_build::jb_object_add(&mut entry, "types", &species_types);
        json_build::jb_object_add(&mut entry, "baseStats", &base_stats);
        json_build::jb_object_add(
            &mut entry,
            "catchRate",
            &json_build::jb_number(row[8] as usize),
        );
        json_build::jb_object_add(
            &mut entry,
            "baseExp",
            &json_build::jb_number(row[9] as usize),
        );
        json_build::jb_object_add(&mut entry, "level1Moves", &level1_moves);
        json_build::jb_object_add(
            &mut entry,
            "growthRate",
            &json_build::jb_string(growth_rate.as_str()),
        );
        json_build::jb_object_add(&mut entry, "tmhm", &tmhm);
        json_build::jb_object_add(&mut entry, "learnset", &learnset);
        json_build::jb_object_add(&mut entry, "evolutions", &evolutions);
        if let Some(front_name) = front {
            let mut sprite = String::from("assets/generated/battle/front/");
            sprite.push_str(front_name.as_str());
            sprite.push_str(".png");
            json_build::jb_object_add(
                &mut entry,
                "spriteFront",
                &json_build::jb_string(sprite.as_str()),
            );
        }
        if let Some(back_name) = back {
            let mut sprite = String::from("assets/generated/battle/back/");
            sprite.push_str(back_name.as_str());
            sprite.push_str(".png");
            json_build::jb_object_add(
                &mut entry,
                "spriteBack",
                &json_build::jb_string(sprite.as_str()),
            );
        }
        json_build::jb_object_add(
            &mut entry,
            "frontSize",
            &json_build::jb_number(row[10] as usize / 16),
        );
        json_build::jb_object_add(&mut entry, "dexEntry", &dex_entry);
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, species.as_str(), &entry);
        index += 1;
    }

    let front_labels = ["FossilAerodactylPic", "FossilKabutopsPic", "GhostPic"];
    let front_names = ["fossilaerodactyl", "fossilkabutops", "ghost"];
    index = 0usize;
    while index < front_labels.len() {
        let mut relative = String::from("battle/front/");
        relative.push_str(front_names[index]);
        relative.push_str(".png");
        if ex_write_compressed_pic(
            save_grant,
            manifest,
            rom_data,
            front_labels[index],
            relative.as_str(),
        )
        .is_none()
        {
            return false;
        }
        index += 1;
    }
    let back_labels = ["RedPicBack", "OldManPicBack"];
    let back_names = ["redb", "oldmanb"];
    index = 0usize;
    while index < back_labels.len() {
        let mut relative = String::from("battle/");
        relative.push_str(back_names[index]);
        relative.push_str(".png");
        if ex_write_compressed_pic(
            save_grant,
            manifest,
            rom_data,
            back_labels[index],
            relative.as_str(),
        )
        .is_none()
        {
            return false;
        }
        index += 1;
    }
    if ex_symbol(manifest, "ProfOakPicBack").is_some() {
        if ex_write_compressed_pic(
            save_grant,
            manifest,
            rom_data,
            "ProfOakPicBack",
            "battle/profoakb.png",
        )
        .is_none()
        {
            return false;
        }
    }

    let (balls_bank, balls_address) = match ex_symbol(manifest, "PokeballTileGraphics") {
        Some(found) => found,
        None => return false,
    };
    if !image::image_write_2bpp_transparent(
        save_grant,
        "assets/generated/battle/balls.png",
        &rom::rom_slice(rom_data, balls_bank, balls_address, 64),
        32,
        8,
    ) {
        return false;
    }

    let card_labels = [
        "TrainerInfoTextBoxTileGraphics",
        "GymLeaderFaceAndBadgeTileGraphics",
        "BadgeNumbersTileGraphics",
        "CircleTile",
    ];
    let card_names = ["trainer_info.png", "badges.png", "badge_numbers.png", "circle_tile.png"];
    let card_widths = [24usize, 16usize, 16usize, 8usize];
    let card_heights = [24usize, 256usize, 32usize, 8usize];
    let card_transparent = [false, true, true, true];
    index = 0usize;
    while index < card_labels.len() {
        let (card_bank, card_address) = match ex_symbol(manifest, card_labels[index]) {
            Some(found) => found,
            None => return false,
        };
        let length = card_widths[index] * card_heights[index] / 4;
        let raw = rom::rom_slice(rom_data, card_bank, card_address, length);
        let mut path = String::from("assets/generated/trainer_card/");
        path.push_str(card_names[index]);
        let wrote = if card_transparent[index] {
            image::image_write_2bpp_transparent(
                save_grant,
                path.as_str(),
                &raw,
                card_widths[index],
                card_heights[index],
            )
        } else {
            image::image_write_2bpp(
                save_grant,
                path.as_str(),
                &raw,
                card_widths[index],
                card_heights[index],
            )
        };
        if !wrote {
            return false;
        }
        index += 1;
    }
    if ex_write_compressed_pic(
        save_grant,
        manifest,
        rom_data,
        "RedPicFront",
        "trainer_card/red.png",
    )
    .is_none()
    {
        return false;
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(
        save_grant,
        "data/generated/pokemon.lua",
        lua_text.as_bytes(),
    )
}

fn ex_trainer_parties(
    manifest: &[u8],
    rom_data: &[u8],
    bank: usize,
    start_address: usize,
    end_address: usize,
) -> Option<String> {
    let mut parties = json_build::jb_array_begin();
    let mut address = start_address;
    while address < end_address {
        let first = rom::rom_byte(rom_data, bank, address);
        address += 1;
        let mut party = json_build::jb_array_begin();
        if first == 0xff {
            loop {
                let level = rom::rom_byte(rom_data, bank, address) as usize;
                address += 1;
                if level == 0 {
                    break;
                }
                let species_value = rom::rom_byte(rom_data, bank, address) as usize;
                address += 1;
                let species = ex_species_name(manifest, species_value);
                let mut mon = json_build::jb_object_begin();
                json_build::jb_object_add(&mut mon, "level", &json_build::jb_number(level));
                json_build::jb_object_add(
                    &mut mon,
                    "species",
                    &json_build::jb_string(species.as_str()),
                );
                json_build::jb_object_end(&mut mon);
                json_build::jb_array_add(&mut party, &mon);
            }
        } else {
            loop {
                let species_value = rom::rom_byte(rom_data, bank, address) as usize;
                address += 1;
                if species_value == 0 {
                    break;
                }
                let species = ex_species_name(manifest, species_value);
                let mut mon = json_build::jb_object_begin();
                json_build::jb_object_add(&mut mon, "level", &json_build::jb_number(first as usize));
                json_build::jb_object_add(
                    &mut mon,
                    "species",
                    &json_build::jb_string(species.as_str()),
                );
                json_build::jb_object_end(&mut mon);
                json_build::jb_array_add(&mut party, &mon);
            }
        }
        json_build::jb_array_end(&mut party);
        json_build::jb_array_add(&mut parties, &party);
    }
    if address != end_address {
        return None;
    }
    json_build::jb_array_end(&mut parties);
    Some(parties)
}

fn ex_trainer_written_contains(written: &[String], wanted: &str) -> bool {
    let mut index = 0usize;
    while index < written.len() {
        if written[index] == wanted {
            return true;
        }
        index += 1;
    }
    false
}

fn ex_trainer_push_written(written: &mut Vec<String>, wanted: &str) {
    let at = written.len();
    written.resize(at + 1, String::new());
    written[at] = String::from(wanted);
}

fn ex_trainer_source_hex2(byte: u8) -> String {
    let mut out = String::new();
    let high = ((byte >> 4) & 0x0f) as usize;
    let low = (byte & 0x0f) as usize;
    let digits = b"0123456789ABCDEF";
    let mut buffer = [0u8; 4];
    out.push_str((digits[high] as char).encode_utf8(&mut buffer));
    let mut buffer2 = [0u8; 4];
    out.push_str((digits[low] as char).encode_utf8(&mut buffer2));
    out
}

fn ex_trainer_source_hex4(word: usize) -> String {
    let mut out = String::new();
    let digits = b"0123456789ABCDEF";
    let mut shift = 12i32;
    while shift >= 0 {
        let nibble = ((word >> (shift as usize)) & 0x0f) as usize;
        let mut buffer = [0u8; 4];
        out.push_str((digits[nibble] as char).encode_utf8(&mut buffer));
        shift -= 4;
    }
    out
}

fn ex_trainer_copy_json(bytes: &[u8]) -> String {
    let mut out = String::new();
    json::jq_write_utf8(&mut out, bytes);
    out
}

fn ex_extract_trainers(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let order_slice = match ex_member_field(manifest, "trainers") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let charmap_slice = match ex_member_field(manifest, "charmap") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let pics_slice = match ex_member_field(manifest, "trainerPics") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order = ex_array_strings(order_slice);
    let (names_bank, mut names_address) = match ex_symbol(manifest, "TrainerNames") {
        Some(found) => found,
        None => return false,
    };
    let (pointers_bank, pointers_address) = match ex_symbol(manifest, "TrainerDataPointers") {
        Some(found) => found,
        None => return false,
    };
    let (money_bank, money_address) = match ex_symbol(manifest, "TrainerPicAndMoneyPointers") {
        Some(found) => found,
        None => return false,
    };
    let (choices_bank, choices_address) = match ex_symbol(manifest, "TrainerClassMoveChoiceModifications") {
        Some(found) => found,
        None => return false,
    };

    let mut decoded_names = Vec::with_capacity(order.len());
    decoded_names.resize(order.len(), String::new());
    let mut index = 0usize;
    while index < order.len() {
        let decoded = match ex_read_string(
            rom_data,
            names_bank,
            names_address,
            charmap_slice,
            0x50,
            32,
        ) {
            Some(found) => found,
            None => return false,
        };
        decoded_names[index] = decoded.0;
        names_address += decoded.1;
        index += 1;
    }

    let mut ai_mods = Vec::with_capacity(order.len());
    ai_mods.resize(order.len(), String::new());
    let mut cursor = choices_address;
    index = 0usize;
    while index < order.len() {
        let mut mods = json_build::jb_array_begin();
        loop {
            let byte_value = rom::rom_byte(rom_data, choices_bank, cursor) as usize;
            cursor += 1;
            if byte_value == 0 {
                break;
            }
            json_build::jb_array_add(&mut mods, &json_build::jb_number(byte_value));
        }
        json_build::jb_array_end(&mut mods);
        ai_mods[index] = mods;
        index += 1;
    }

    let mut party_starts = Vec::with_capacity(order.len());
    party_starts.resize(order.len(), 0usize);
    index = 0usize;
    while index < order.len() {
        party_starts[index] = rom::rom_word(rom_data, pointers_bank, pointers_address + index * 2);
        index += 1;
    }
    let mut party_ends = Vec::with_capacity(order.len());
    party_ends.resize(order.len(), 0usize);
    index = 0usize;
    while index < order.len() {
        if index + 1 < party_starts.len() {
            party_ends[index] = party_starts[index + 1];
        } else {
            let trainer_ai = match ex_symbol(manifest, "TrainerAI") {
                Some(found) => found,
                None => return false,
            };
            party_ends[index] = trainer_ai.1;
        }
        index += 1;
    }

    let mut out_table = json_build::jb_object_begin();
    let mut written = Vec::with_capacity(order.len());
    written.resize(0, String::new());
    index = 0usize;
    while index < order.len() {
        let label = order[index].clone();
        let mut trainer_id = String::from("OPP_");
        trainer_id.push_str(label.as_str());
        let raw_money = rom::rom_slice(rom_data, money_bank, money_address + index * 5 + 2, 3);
        let base_money = ex_bcd(&raw_money) / 100;

        let picture_item = json::jq_array_item(pics_slice, index);
        let mut pic_path = String::new();
        let mut has_pic = false;
        if let Some((pic_start, pic_end)) = picture_item {
            let pic = &pics_slice[pic_start..pic_end];
            let pos = json::jq_space_end(pic, 0);
            if pos < pic.len() && pic[pos] == b'{' {
                let image_base = match ex_string_member(pic, "imageBase") {
                    Some(found) => found,
                    None => return false,
                };
                if !ex_trainer_written_contains(&written, image_base.as_str()) {
                    let pic_label = match ex_string_member(pic, "label") {
                        Some(found) => found,
                        None => return false,
                    };
                    let mut relative = String::from("battle/trainers/");
                    relative.push_str(image_base.as_str());
                    relative.push_str(".png");
                    if ex_write_compressed_pic(
                        save_grant,
                        manifest,
                        rom_data,
                        pic_label.as_str(),
                        relative.as_str(),
                    )
                    .is_none()
                    {
                        return false;
                    }
                    ex_trainer_push_written(&mut written, image_base.as_str());
                }
                match ex_string_member(pic, "path") {
                    Some(found) => {
                        pic_path = found;
                        has_pic = true;
                    }
                    None => {}
                }
            }
        }

        let parties = match ex_trainer_parties(
            manifest,
            rom_data,
            pointers_bank,
            party_starts[index],
            party_ends[index],
        ) {
            Some(found) => found,
            None => return false,
        };

        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "id", &json_build::jb_string(trainer_id.as_str()));
        json_build::jb_object_add(&mut entry, "index", &json_build::jb_number(index + 1));
        json_build::jb_object_add(
            &mut entry,
            "name",
            &json_build::jb_string(decoded_names[index].as_str()),
        );
        json_build::jb_object_add(
            &mut entry,
            "source",
            &json_build::jb_string("ROM:TrainerDataPointers"),
        );
        if has_pic {
            json_build::jb_object_add(&mut entry, "pic", &json_build::jb_string(pic_path.as_str()));
        }
        json_build::jb_object_add(&mut entry, "baseMoney", &json_build::jb_number(base_money));
        json_build::jb_object_add(&mut entry, "aiMods", &ai_mods[index]);
        json_build::jb_object_add(&mut entry, "parties", &parties);
        json_build::jb_object_end(&mut entry);
        json_build::jb_object_add(&mut out_table, trainer_id.as_str(), &entry);
        index += 1;
    }

    if ex_symbol(manifest, "SpecialTrainerMoves").is_some() {
        let (special_bank, mut special_address) = match ex_symbol(manifest, "SpecialTrainerMoves") {
            Some(found) => found,
            None => return false,
        };
        loop {
            let class_id = rom::rom_byte(rom_data, special_bank, special_address) as usize;
            if class_id == 0xff {
                break;
            }
            let party_no = rom::rom_byte(rom_data, special_bank, special_address + 1) as usize;
            special_address += 2;
            let mut rows = json_build::jb_array_begin();
            loop {
                let mon = rom::rom_byte(rom_data, special_bank, special_address) as usize;
                special_address += 1;
                if mon == 0 {
                    break;
                }
                let slot = rom::rom_byte(rom_data, special_bank, special_address) as usize;
                let move_value = rom::rom_byte(rom_data, special_bank, special_address + 1) as usize;
                special_address += 2;
                let mut row = json_build::jb_object_begin();
                json_build::jb_object_add(&mut row, "mon", &json_build::jb_number(mon));
                json_build::jb_object_add(&mut row, "slot", &json_build::jb_number(slot));
                match ex_move_name(manifest, move_value) {
                    Some(move_name) => {
                        json_build::jb_object_add(
                            &mut row,
                            "move",
                            &json_build::jb_string(move_name.as_str()),
                        );
                    }
                    None => {}
                }
                json_build::jb_object_end(&mut row);
                json_build::jb_array_add(&mut rows, &row);
            }
            json_build::jb_array_end(&mut rows);
            if class_id > 0 && class_id <= order.len() {
                let mut trainer_id = String::from("OPP_");
                trainer_id.push_str(order[class_id - 1].as_str());
                let entry_range = match ex_member_field(out_table.as_bytes(), trainer_id.as_str()) {
                    Some(found) => found,
                    None => return false,
                };
                let mut entry_json = ex_trainer_copy_json(
                    &out_table.as_bytes()[entry_range.0..entry_range.1]);
                if entry_json.len() > 0 {
                    let last_pos = entry_json.len() - 1;
                    if entry_json.as_bytes()[last_pos] == b'}' {
                        let mut rebuilt = ex_trainer_copy_json(
                            &entry_json.as_bytes()[0..last_pos]);
                        let has_special = ex_member_field(entry_json.as_bytes(), "specialMoves").is_some();
                        if has_special {
                            let special_range = match ex_member_field(entry_json.as_bytes(), "specialMoves") {
                                Some(found) => found,
                                None => return false,
                            };
                            let mut special_json = ex_trainer_copy_json(
                                &entry_json.as_bytes()[special_range.0..special_range.1]);
                            if special_json.len() > 1 && special_json.as_bytes()[special_json.len() - 1] == b']' {
                                let mut special_rebuilt = ex_trainer_copy_json(
                                    &special_json.as_bytes()[0..special_json.len() - 1]);
                                let mut special_entry = json_build::jb_object_begin();
                                json_build::jb_object_add(&mut special_entry, "party", &json_build::jb_number(party_no));
                                json_build::jb_object_add(&mut special_entry, "moves", &rows);
                                json_build::jb_object_end(&mut special_entry);
                                if special_rebuilt.len() > 1 {
                                    special_rebuilt.push(',');
                                }
                                special_rebuilt.push_str(special_entry.as_str());
                                special_rebuilt.push(']');
                                let mut before = ex_trainer_copy_json(
                                    &entry_json.as_bytes()[0..special_range.0]);
                                let mut after = ex_trainer_copy_json(
                                    &entry_json.as_bytes()[special_range.1..entry_json.len()]);
                                rebuilt = before;
                                rebuilt.push_str(special_rebuilt.as_str());
                                rebuilt.push_str(after.as_str());
                                let mut new_out = json_build::jb_object_begin();
                                let keys = json::jq_object_keys(out_table.as_bytes());
                                let mut ki = 0usize;
                                while ki < keys.len() {
                                    let key_name = keys[ki].as_str();
                                    if key_name == trainer_id.as_str() {
                                        json_build::jb_object_add(&mut new_out, key_name, rebuilt.as_str());
                                    } else {
                                        let other_range = match ex_member_field(out_table.as_bytes(), key_name) {
                                            Some(found) => found,
                                            None => return false,
                                        };
                                        let mut other_json = ex_trainer_copy_json(
                                            &out_table.as_bytes()[other_range.0..other_range.1]);
                                        json_build::jb_object_add(&mut new_out, key_name, other_json.as_str());
                                    }
                                    ki += 1;
                                }
                                json_build::jb_object_end(&mut new_out);
                                out_table = new_out;
                                continue;
                            }
                        }
                        let mut special_entry = json_build::jb_object_begin();
                        json_build::jb_object_add(&mut special_entry, "party", &json_build::jb_number(party_no));
                        json_build::jb_object_add(&mut special_entry, "moves", &rows);
                        json_build::jb_object_end(&mut special_entry);
                        let mut special_list = json_build::jb_array_begin();
                        json_build::jb_array_add(&mut special_list, &special_entry);
                        json_build::jb_array_end(&mut special_list);
                        rebuilt.push(',');
                        json_build::jb_quote("specialMoves", &mut rebuilt);
                        rebuilt.push(':');
                        rebuilt.push_str(special_list.as_str());
                        rebuilt.push('}');
                        let mut new_out = json_build::jb_object_begin();
                        let keys = json::jq_object_keys(out_table.as_bytes());
                        let mut ki = 0usize;
                        while ki < keys.len() {
                            let key_name = keys[ki].as_str();
                            if key_name == trainer_id.as_str() {
                                json_build::jb_object_add(&mut new_out, key_name, rebuilt.as_str());
                            } else {
                                let other_range = match ex_member_field(out_table.as_bytes(), key_name) {
                                    Some(found) => found,
                                    None => return false,
                                };
                                let mut other_json = ex_trainer_copy_json(
                                    &out_table.as_bytes()[other_range.0..other_range.1]);
                                json_build::jb_object_add(&mut new_out, key_name, other_json.as_str());
                            }
                            ki += 1;
                        }
                        json_build::jb_object_end(&mut new_out);
                        out_table = new_out;
                    }
                }
            }
        }
    }

    if ex_symbol(manifest, "JessieJamesPic").is_some() {
        let relative = "battle/trainers/jessie_james.png";
        if ex_write_compressed_pic(save_grant, manifest, rom_data, "JessieJamesPic", relative).is_none() {
            return false;
        }
        let trainer_id = String::from("OPP_ROCKET");
        if ex_member_field(out_table.as_bytes(), trainer_id.as_str()).is_some() {
            let mut new_out = json_build::jb_object_begin();
            let keys = json::jq_object_keys(out_table.as_bytes());
            let mut ki = 0usize;
            while ki < keys.len() {
                let key_name = keys[ki].as_str();
                let entry_range = match ex_member_field(out_table.as_bytes(), key_name) {
                    Some(found) => found,
                    None => return false,
                };
                let mut entry_json = ex_trainer_copy_json(
                    &out_table.as_bytes()[entry_range.0..entry_range.1]);
                if key_name == trainer_id.as_str() {
                    if entry_json.len() > 0 && entry_json.as_bytes()[entry_json.len() - 1] == b'}' {
                        let mut rebuilt = ex_trainer_copy_json(
                            &entry_json.as_bytes()[0..entry_json.len() - 1]);
                        rebuilt.push(',');
                        json_build::jb_quote("picJessieJames", &mut rebuilt);
                        rebuilt.push(':');
                        let mut full = String::from("assets/generated/");
                        full.push_str(relative);
                        rebuilt.push_str(json_build::jb_string(full.as_str()).as_str());
                        rebuilt.push('}');
                        entry_json = rebuilt;
                    }
                }
                json_build::jb_object_add(&mut new_out, key_name, entry_json.as_str());
                ki += 1;
            }
            json_build::jb_object_end(&mut new_out);
            out_table = new_out;
        }
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/trainers.lua", lua_text.as_bytes())
}

fn ex_wild_table(
    manifest: &[u8],
    rom_data: &[u8],
    bank: usize,
    address: usize,
) -> Option<(String, String, usize)> {
    let mut cursor = address;
    let grass_rate = rom::rom_byte(rom_data, bank, cursor) as usize;
    cursor += 1;
    let mut grass = json_build::jb_object_begin();
    json_build::jb_object_add(&mut grass, "rate", &json_build::jb_number(grass_rate));
    let mut grass_slots = json_build::jb_array_begin();
    if grass_rate != 0 {
        let mut slot_index = 0usize;
        while slot_index < 10 {
            let level = rom::rom_byte(rom_data, bank, cursor) as usize;
            let species_value = rom::rom_byte(rom_data, bank, cursor + 1) as usize;
            cursor += 2;
            let species = ex_species_name(manifest, species_value);
            let mut slot = json_build::jb_object_begin();
            json_build::jb_object_add(&mut slot, "level", &json_build::jb_number(level));
            json_build::jb_object_add(
                &mut slot,
                "species",
                &json_build::jb_string(species.as_str()),
            );
            json_build::jb_object_end(&mut slot);
            json_build::jb_array_add(&mut grass_slots, &slot);
            slot_index += 1;
        }
    }
    json_build::jb_array_end(&mut grass_slots);
    json_build::jb_object_add(&mut grass, "slots", &grass_slots);
    json_build::jb_object_end(&mut grass);

    let water_rate = rom::rom_byte(rom_data, bank, cursor) as usize;
    cursor += 1;
    let mut water = json_build::jb_object_begin();
    json_build::jb_object_add(&mut water, "rate", &json_build::jb_number(water_rate));
    let mut water_slots = json_build::jb_array_begin();
    if water_rate != 0 {
        let mut slot_index = 0usize;
        while slot_index < 10 {
            let level = rom::rom_byte(rom_data, bank, cursor) as usize;
            let species_value = rom::rom_byte(rom_data, bank, cursor + 1) as usize;
            cursor += 2;
            let species = ex_species_name(manifest, species_value);
            let mut slot = json_build::jb_object_begin();
            json_build::jb_object_add(&mut slot, "level", &json_build::jb_number(level));
            json_build::jb_object_add(
                &mut slot,
                "species",
                &json_build::jb_string(species.as_str()),
            );
            json_build::jb_object_end(&mut slot);
            json_build::jb_array_add(&mut water_slots, &slot);
            slot_index += 1;
        }
    }
    json_build::jb_array_end(&mut water_slots);
    json_build::jb_object_add(&mut water, "slots", &water_slots);
    json_build::jb_object_end(&mut water);

    Some((grass, water, cursor))
}

fn ex_extract_encounters(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match ex_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let map_order_slice = match ex_member_field(constants, "mapOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let map_order = ex_array_strings(map_order_slice);
    let (pointers_bank, pointers_address) = match ex_symbol(manifest, "WildDataPointers") {
        Some(found) => found,
        None => return false,
    };
    let (nothing_bank, nothing_address) = match ex_symbol(manifest, "NothingWildMons") {
        Some(found) => found,
        None => return false,
    };
    if nothing_bank != pointers_bank {
        // Lua compares address only in effect? It does `address ~= nothing.address`.
        // Keep same behavior: compare address value.
    }

    let mut out_table = json_build::jb_object_begin();
    let mut index = 0usize;
    while index < map_order.len() {
        let pointer_address = rom::rom_word(rom_data, pointers_bank, pointers_address + index * 2);
        if pointer_address != nothing_address {
            let tables = match ex_wild_table(manifest, rom_data, pointers_bank, pointer_address) {
                Some(found) => found,
                None => return false,
            };
            let grass = tables.0;
            let water = tables.1;
            let mut source = String::from("ROM:");
            source.push_str(ex_trainer_source_hex2(pointers_bank as u8).as_str());
            source.push(':');
            source.push_str(ex_trainer_source_hex4(pointer_address).as_str());

            let mut entry = json_build::jb_object_begin();
            json_build::jb_object_add(&mut entry, "source", &json_build::jb_string(source.as_str()));
            let grass_has = ex_wild_table_has_content(grass.as_bytes());
            let water_has = ex_wild_table_has_content(water.as_bytes());
            if grass_has {
                json_build::jb_object_add(&mut entry, "grass", grass.as_str());
            }
            if water_has {
                json_build::jb_object_add(&mut entry, "water", water.as_str());
            }
            json_build::jb_object_end(&mut entry);
            json_build::jb_object_add(&mut out_table, map_order[index].as_str(), &entry);
        }
        index += 1;
    }

    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(
        save_grant,
        "data/generated/encounters.lua",
        lua_text.as_bytes(),
    )
}

fn ex_wild_table_has_content(table_json: &[u8]) -> bool {
    let rate_range = match ex_member_field(table_json, "rate") {
        Some(found) => found,
        None => return false,
    };
    let rate_value = json::jq_number(&table_json[rate_range.0..rate_range.1]) as usize;
    if rate_value != 0 {
        return true;
    }
    let slots_range = match ex_member_field(table_json, "slots") {
        Some(found) => found,
        None => return false,
    };
    json::jq_array_count(&table_json[slots_range.0..slots_range.1]) > 0
}
// Dialogue extraction ported from RomExtractor.lua lines 1509-1654.
// Intended to be compiled in the extract.rs module (uses its ex_* helpers and
// its existing crate imports).

fn ex_text_glyph(manifest: &[u8], value: usize) -> String {
    if value == 0x4b {
        return String::from("{_CONT}");
    }
    if value == 0x4c {
        return String::from("{SCROLL}");
    }
    if value == 0x6d {
        return String::from("{COLON}");
    }
    if value == 0xf0 {
        return String::from("\u{00a5}");
    }

    let mut fallback = String::from("{BYTE:");
    fallback.push_str(ex_hex_padded(value, 2).as_str());
    fallback.push('}');

    let charmap_range = match ex_member_field(manifest, "charmap") {
        Some(found) => found,
        None => return fallback,
    };
    let charmap = &manifest[charmap_range.0..charmap_range.1];
    let key = json_build::jb_number(value);
    let glyph_value = match ex_member_field(charmap, key.as_str()) {
        Some(found) => json::jq_string_value(&charmap[found.0..found.1]),
        None => return fallback,
    };

    // home/text.asm:186: a lone <TOKEN> charmaps to the {TOKEN} text command.
    let glyph_bytes = glyph_value.as_bytes();
    if glyph_bytes.len() >= 2 && glyph_bytes[0] == b'<' && glyph_bytes[glyph_bytes.len() - 1] == b'>' {
        let last = glyph_bytes.len() - 1;
        let mut at = 1usize;
        let mut plain = true;
        while at < last {
            if glyph_bytes[at] == b'<' || glyph_bytes[at] == b'>' {
                plain = false;
                break;
            }
            at += 1;
        }
        if plain {
            let mut converted = String::new();
            converted.push('{');
            json::jq_write_utf8(&mut converted, &glyph_bytes[1..last]);
            converted.push('}');
            return converted;
        }
    }
    glyph_value
}

fn ex_decode_text_commands(
    manifest: &[u8],
    rom_data: &[u8],
    bank: usize,
    address: usize,
    substitutions_json: Option<&[u8]>,
) -> Option<String> {
    let mut substitution_count = 0usize;
    if let Some(found) = substitutions_json {
        substitution_count = json::jq_array_count(found);
    }

    let mut cursor = address;
    let mut pending = 1usize;
    let mut pieces: Vec<String> = Vec::with_capacity(8192);
    pieces.resize(8192, String::new());
    let mut pieces_len = 0usize;
    let mut done = false;
    let mut attempt = 0usize;

    while attempt < 4096 {
        let command = rom::rom_byte(rom_data, bank, cursor) as usize;
        cursor += 1;

        if command == 0x50 {
            if pending <= substitution_count {
                return None;
            }
            if pieces_len > 0 {
                if pieces_len >= 8192 {
                    return None;
                }
                pieces[pieces_len] = String::from("{DONE}");
                pieces_len += 1;
            }
            done = true;
            break;
        } else if command == 0 {
            let mut glyph_attempt = 0usize;
            loop {
                if glyph_attempt >= 4096 {
                    return None;
                }
                glyph_attempt += 1;
                let glyph_byte = rom::rom_byte(rom_data, bank, cursor) as usize;
                cursor += 1;
                if glyph_byte == 0x50 {
                    break;
                }
                if glyph_byte == 0x57 || glyph_byte == 0x58 || glyph_byte == 0x5f {
                    if pending <= substitution_count {
                        return None;
                    }
                    if glyph_byte != 0x5f && pieces_len > 0 {
                        if pieces_len >= 8192 {
                            return None;
                        }
                        if glyph_byte == 0x58 {
                            pieces[pieces_len] = String::from("{PROMPT}");
                        } else {
                            pieces[pieces_len] = String::from("{DONE}");
                        }
                        pieces_len += 1;
                    }
                    done = true;
                    break;
                }
                if pieces_len >= 8192 {
                    return None;
                }
                pieces[pieces_len] = ex_text_glyph(manifest, glyph_byte);
                pieces_len += 1;
            }
            if done {
                break;
            }
        } else if command == 1 || command == 2 || command == 9 {
            let substitutions = match substitutions_json {
                Some(found) => found,
                None => return None,
            };
            if pending > substitution_count {
                return None;
            }
            let entry_range = json::jq_array_item(substitutions, pending - 1)?;
            let entry = &substitutions[entry_range.0..entry_range.1];
            let expected_range = json::jq_array_item(entry, 0)?;
            let expected = json::jq_number(&entry[expected_range.0..expected_range.1]) as usize;
            if expected != command {
                return None;
            }
            let replacement_range = json::jq_array_item(entry, 1)?;
            if pieces_len >= 8192 {
                return None;
            }
            pieces[pieces_len] = json::jq_string_value(
                &entry[replacement_range.0..replacement_range.1],
            );
            pieces_len += 1;
            pending += 1;
            if command == 1 {
                cursor += 2;
            } else {
                cursor += 3;
            }
        } else {
            return None;
        }
        attempt += 1;
    }

    if !done {
        return None;
    }
    let mut out = String::new();
    let mut index = 0usize;
    while index < pieces_len {
        out.push_str(pieces[index].as_str());
        index += 1;
    }
    Some(out)
}

fn ex_extract_text(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let metadata_range = match ex_member_field(manifest, "text") {
        Some(found) => found,
        None => return false,
    };
    let metadata = &manifest[metadata_range.0..metadata_range.1];
    let labels_range = match ex_member_field(metadata, "labels") {
        Some(found) => found,
        None => return false,
    };
    let labels_slice = &metadata[labels_range.0..labels_range.1];
    let dynamic_range = match ex_member_field(metadata, "dynamic") {
        Some(found) => found,
        None => return false,
    };
    let dynamic_slice = &metadata[dynamic_range.0..dynamic_range.1];
    let pointers_range = match ex_member_field(metadata, "pointers") {
        Some(found) => found,
        None => return false,
    };
    let pointers_slice = &metadata[pointers_range.0..pointers_range.1];
    let headers_range = match ex_member_field(metadata, "trainerHeaders") {
        Some(found) => found,
        None => return false,
    };
    let headers_slice = &metadata[headers_range.0..headers_range.1];
    let charmap_range = match ex_member_field(manifest, "charmap") {
        Some(found) => found,
        None => return false,
    };
    let charmap = &manifest[charmap_range.0..charmap_range.1];

    let mut texts_json = json_build::jb_object_begin();

    let label_count = json::jq_array_count(labels_slice);
    let mut index = 0usize;
    while index < label_count {
        let label = match ex_array_string_at(labels_slice, index) {
            Some(found) => found,
            None => return false,
        };
        let (bank, address) = match ex_symbol(manifest, label.as_str()) {
            Some(found) => found,
            None => return false,
        };
        let substitutions = match ex_member_field(dynamic_slice, label.as_str()) {
            Some(found) => Some(&dynamic_slice[found.0..found.1]),
            None => None,
        };
        let decoded = match ex_decode_text_commands(manifest, rom_data, bank, address, substitutions) {
            Some(found) => found,
            None => return false,
        };
        json_build::jb_object_add(
            &mut texts_json,
            label.as_str(),
            &json_build::jb_string(decoded.as_str()),
        );
        index += 1;
    }

    // pokered engine/battle/core.asm:2051, pokeyellow engine/battle/core.asm:2135-2138
    let battle_labels = [
        "DisplayBattleMenu.oldManName",
        "DisplayBattleMenu.profOakName",
    ];
    index = 0usize;
    while index < battle_labels.len() {
        let label = battle_labels[index];
        if index == 0 || ex_symbol(manifest, label).is_some() {
            let (bank, address) = match ex_symbol(manifest, label) {
                Some(found) => found,
                None => return false,
            };
            let decoded = match ex_read_string(rom_data, bank, address, charmap, 0x50, 4096) {
                Some(found) => found,
                None => return false,
            };
            json_build::jb_object_add(
                &mut texts_json,
                label,
                &json_build::jb_string(decoded.0.as_str()),
            );
        }
        index += 1;
    }

    let extra_labels = [
        "TradeCenter_SelectMon.statsTrade",
        "CancelTextString",
        "TradeCompleted",
        "TradeCanceled",
        "WaitingText",
        "YouWinText",
        "YouLoseText",
        "DrawText",
        "TwoOptionMenuStrings.TradeCancelMenu",
        "HowToLinkText",
        "EnemyText",
        "BattleMenuText",
        "SafariZoneBattleMenuText",
        "WhichTechniqueString",
        "DisabledText",
        "TypeText",
        "PrintStatsBox.StatsText",
        "NicknameTextString",
        "YourTextString",
        "RivalsTextString",
        "NameTextString",
        "TwoOptionMenuStrings.HealCancelMenu",
        "SomeonesPCText",
        "BillsPCText",
        "PlayersPCText",
        "OaksPCText",
        "PKMNLeaguePCText",
        "LogOffPCText",
    ];
    index = 0usize;
    while index < extra_labels.len() {
        let label = extra_labels[index];
        let (bank, address) = match ex_symbol(manifest, label) {
            Some(found) => found,
            None => return false,
        };
        let decoded = match ex_read_string(rom_data, bank, address, charmap, 0x50, 4096) {
            Some(found) => found,
            None => return false,
        };
        json_build::jb_object_add(
            &mut texts_json,
            label,
            &json_build::jb_string(decoded.0.as_str()),
        );
        index += 1;
    }

    if let Some((bank, address)) = ex_symbol(manifest, "NowSavingString") {
        let decoded = match ex_read_string(rom_data, bank, address, charmap, 0x50, 4096) {
            Some(found) => found,
            None => return false,
        };
        json_build::jb_object_add(
            &mut texts_json,
            "NowSavingString",
            &json_build::jb_string(decoded.0.as_str()),
        );
    }

    let counted_labels = ["StatModTextStrings", "VitaminStats"];
    let counted_totals = [6usize, 5usize];
    index = 0usize;
    while index < counted_labels.len() {
        let label = counted_labels[index];
        let (bank, mut counted_address) = match ex_symbol(manifest, label) {
            Some(found) => found,
            None => return false,
        };
        let total = counted_totals[index];
        let mut entry_number = 1usize;
        while entry_number <= total {
            let decoded = match ex_read_string(rom_data, bank, counted_address, charmap, 0x50, 4096) {
                Some(found) => found,
                None => return false,
            };
            let mut key = String::from(label);
            key.push('.');
            key.push_str(json_build::jb_number(entry_number).as_str());
            json_build::jb_object_add(
                &mut texts_json,
                key.as_str(),
                &json_build::jb_string(decoded.0.as_str()),
            );
            counted_address += decoded.1;
            entry_number += 1;
        }
        index += 1;
    }

    if let Some((bank, address)) = ex_symbol(manifest, "DiplomaText") {
        let decoded = match ex_read_string(rom_data, bank, address + 1, charmap, 0x10, 4096) {
            Some(found) => found,
            None => return false,
        };
        json_build::jb_object_add(
            &mut texts_json,
            "DiplomaText",
            &json_build::jb_string(decoded.0.as_str()),
        );

        let printer_labels = [
            "DiplomaPlayer",
            "DiplomaCongrats",
            "DiplomaGameFreak",
            "DiplomaPlayTime",
            "Printer_PrepareSurfingMinigameHighScoreTileMap.PikachusBeachString",
            "Printer_PrepareSurfingMinigameHighScoreTileMap.HiScoreString",
            "Printer_PrepareSurfingMinigameHighScoreTileMap.PointsString",
            "Printer_GetMonStats.OT",
            "Printer_GetMonStats.Stats",
            "Printer_GetMonStats.Blank",
        ];
        index = 0usize;
        while index < printer_labels.len() {
            let label = printer_labels[index];
            let (label_bank, label_address) = match ex_symbol(manifest, label) {
                Some(found) => found,
                None => return false,
            };
            let label_text = match ex_read_string(rom_data, label_bank, label_address, charmap, 0x50, 4096) {
                Some(found) => found,
                None => return false,
            };
            json_build::jb_object_add(
                &mut texts_json,
                label,
                &json_build::jb_string(label_text.0.as_str()),
            );
            index += 1;
        }
    }

    if let Some((bank, address)) = ex_symbol(manifest, "ItemUseMedicine.emptyPartyText") {
        let decoded = match ex_decode_text_commands(manifest, rom_data, bank, address, None) {
            Some(found) => found,
            None => return false,
        };
        json_build::jb_object_add(
            &mut texts_json,
            "ItemUseMedicine.emptyPartyText",
            &json_build::jb_string(decoded.as_str()),
        );
    }
    json_build::jb_object_end(&mut texts_json);

    let mut headers_json = json_build::jb_object_begin();
    let map_labels = json::jq_object_keys(headers_slice);
    index = 0usize;
    while index < map_labels.len() {
        let map_label = map_labels[index].as_str();
        let per_map_range = match ex_member_field(headers_slice, map_label) {
            Some(found) => found,
            None => return false,
        };
        let per_map = &headers_slice[per_map_range.0..per_map_range.1];
        let mut converted = json_build::jb_object_begin();
        let index_keys = json::jq_object_keys(per_map);
        let mut inner = 0usize;
        while inner < index_keys.len() {
            let index_key = index_keys[inner].as_str();
            let digits = index_key.as_bytes();
            if digits.is_empty() {
                return false;
            }
            let mut digit = 0usize;
            while digit < digits.len() {
                if digits[digit] < b'0' || digits[digit] > b'9' {
                    return false;
                }
                digit += 1;
            }
            let header_range = match ex_member_field(per_map, index_key) {
                Some(found) => found,
                None => return false,
            };
            let mut header_fragment = String::new();
            json::jq_write_utf8(
                &mut header_fragment,
                &per_map[header_range.0..header_range.1],
            );
            json_build::jb_object_add_index(
                &mut converted,
                json::jq_number(digits) as usize,
                header_fragment.as_str(),
            );
            inner += 1;
        }
        json_build::jb_object_end(&mut converted);
        json_build::jb_object_add(&mut headers_json, map_label, &converted);
        index += 1;
    }
    json_build::jb_object_end(&mut headers_json);

    let texts_lua = lua_writer::jw_encode_json(texts_json.as_bytes());
    let pointers_lua = lua_writer::jw_encode_json(pointers_slice);
    let headers_lua = lua_writer::jw_encode_json(headers_json.as_bytes());
    if !cache::cache_write(save_grant, "data/generated/text.lua", texts_lua.as_bytes()) {
        return false;
    }
    if !cache::cache_write(
        save_grant,
        "data/generated/text_pointers.lua",
        pointers_lua.as_bytes(),
    ) {
        return false;
    }
    cache::cache_write(
        save_grant,
        "data/generated/trainer_headers.lua",
        headers_lua.as_bytes(),
    )
}
// Audio extraction stage ported from gen1recomp's RomExtractor.lua.
// Emits programs.bin, the 42 Pikachu cry WAVs, and data/generated/audio.lua.


fn aa_member_range(bytes: &[u8], wanted: &str) -> Option<(usize, usize)> {
    json::jq_member_range(bytes, wanted)
}

fn aa_number_member(bytes: &[u8], key: &str) -> Option<usize> {
    let found = aa_member_range(bytes, key)?;
    Some(json::jq_number(&bytes[found.0..found.1]) as usize)
}

fn aa_copy_json(bytes: &[u8]) -> String {
    let mut out = String::new();
    json::jq_write_utf8(&mut out, bytes);
    out
}

fn aa_is_object(bytes: &[u8]) -> bool {
    let pos = json::jq_space_end(bytes, 0);
    pos < bytes.len() && bytes[pos] == b'{'
}

fn aa_is_array(bytes: &[u8]) -> bool {
    let pos = json::jq_space_end(bytes, 0);
    pos < bytes.len() && bytes[pos] == b'['
}

fn aa_starts_with(haystack: &str, prefix: &str) -> bool {
    let haystack_bytes = haystack.as_bytes();
    let prefix_bytes = prefix.as_bytes();
    if prefix_bytes.len() > haystack_bytes.len() {
        return false;
    }
    let mut index = 0usize;
    while index < prefix_bytes.len() {
        if haystack_bytes[index] != prefix_bytes[index] {
            return false;
        }
        index += 1;
    }
    true
}

fn aa_offset(bank: usize, address: usize) -> Option<usize> {
    if bank == 0 {
        if address < 0x4000 {
            return Some(address);
        }
        return None;
    }
    if address < 0x4000 || address >= 0x8000 {
        return None;
    }
    let base = match bank.checked_mul(0x4000) {
        Some(found) => found,
        None => return None,
    };
    match base.checked_add(address - 0x4000) {
        Some(found) => Some(found),
        None => None,
    }
}

fn aa_rom_bytes(rom_data: &[u8], bank: usize, address: usize, length: usize) -> Option<Vec<u8>> {
    let start = aa_offset(bank, address)?;
    if length > rom_data.len() || start > rom_data.len() - length {
        return None;
    }
    Some(rom::rom_slice(rom_data, bank, address, length))
}

fn aa_symbol(manifest: &[u8], name: &str) -> Option<(usize, usize)> {
    let symbols_range = aa_member_range(manifest, "symbols")?;
    let symbols = &manifest[symbols_range.0..symbols_range.1];
    let field_range = aa_member_range(symbols, name)?;
    let field = &symbols[field_range.0..field_range.1];
    let bank_item = json::jq_array_item(field, 0)?;
    let address_item = json::jq_array_item(field, 1)?;
    let bank = json::jq_number(&field[bank_item.0..bank_item.1]) as usize;
    let address = json::jq_number(&field[address_item.0..address_item.1]) as usize;
    Some((bank, address))
}

fn aa_number_padded2(value: usize) -> String {
    let mut out = String::new();
    if value < 10 {
        out.push('0');
    }
    out.push_str(&json_build::jb_number(value));
    out
}

fn aa_wav_u16(out: &mut Vec<u8>, value: usize) {
    out.push((value % 256) as u8);
    out.push(((value / 256) % 256) as u8);
}

fn aa_wav_u32(out: &mut Vec<u8>, value: usize) {
    out.push((value % 256) as u8);
    out.push(((value / 256) % 256) as u8);
    out.push(((value / 65536) % 256) as u8);
    out.push(((value / 16777216) % 256) as u8);
}

fn aa_i16_le(level: f64) -> [u8; 2] {
    let scaled = level * 32767.0;
    let biased = if level >= 0.0 { scaled + 0.5 } else { scaled - 0.5 };
    let mut whole = biased.floor() as i64;
    if whole > 32767 {
        whole = 32767;
    }
    if whole < -32768 {
        whole = -32768;
    }
    let mut encoded = whole;
    if encoded < 0 {
        encoded += 65536;
    }
    let low = (encoded % 256) as u8;
    let high = ((encoded / 256) % 256) as u8;
    [low, high]
}

fn aa_write_pika_wavs(
    save_grant: u64,
    rom_data: &[u8],
    pointer_bank: usize,
    pointer_address: usize,
) -> Option<usize> {
    let clip_count = 42usize;
    let sample_rate = 22050usize;
    let on_level = (0xE0 as f64 - 128.0) / 128.0;
    let off_level = (0x20 as f64 - 128.0) / 128.0;
    let mut index = 0usize;
    while index < clip_count {
        let row = aa_rom_bytes(rom_data, pointer_bank, pointer_address + index * 3, 3)?;
        let clip_bank = row[0] as usize;
        let clip_address = row[1] as usize + (row[2] as usize) * 0x100;
        let header = aa_rom_bytes(rom_data, clip_bank, clip_address, 2)?;
        let pcm_length = header[0] as usize + (header[1] as usize) * 0x100;
        let raw = aa_rom_bytes(rom_data, clip_bank, clip_address + 2, pcm_length)?;
        let mut pcm = Vec::with_capacity(raw.len() * 32);
        let mut raw_index = 0usize;
        while raw_index < raw.len() {
            let packed = raw[raw_index];
            let mut shift = 7usize;
            loop {
                let sample_level = if (packed >> shift) & 1 != 0 {
                    on_level
                } else {
                    off_level
                };
                let sample_bytes = aa_i16_le(sample_level);
                pcm.push(sample_bytes[0]);
                pcm.push(sample_bytes[1]);
                pcm.push(sample_bytes[0]);
                pcm.push(sample_bytes[1]);
                if shift == 0 {
                    break;
                }
                shift -= 1;
            }
            raw_index += 1;
        }
        let mut wav = Vec::with_capacity(44 + pcm.len());
        wav.extend_from_slice(b"RIFF");
        aa_wav_u32(&mut wav, 36 + pcm.len());
        wav.extend_from_slice(b"WAVEfmt ");
        aa_wav_u32(&mut wav, 16);
        aa_wav_u16(&mut wav, 1);
        aa_wav_u16(&mut wav, 2);
        aa_wav_u32(&mut wav, sample_rate);
        aa_wav_u32(&mut wav, sample_rate * 4);
        aa_wav_u16(&mut wav, 4);
        aa_wav_u16(&mut wav, 16);
        wav.extend_from_slice(b"data");
        aa_wav_u32(&mut wav, pcm.len());
        wav.extend_from_slice(pcm.as_slice());
        let mut path = String::from("assets/generated/audio/pika_cries/cry_");
        path.push_str(&aa_number_padded2(index + 1));
        path.push_str(".wav");
        if !cache::cache_write(save_grant, path.as_str(), wav.as_slice()) {
            return None;
        }
        index += 1;
    }
    Some(clip_count)
}

fn ex_extract_audio(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let audio_range = match aa_member_range(manifest, "audio") {
        Some(found) => found,
        None => return false,
    };
    let audio = &manifest[audio_range.0..audio_range.1];
    if !aa_is_object(audio) {
        return false;
    }
    let constants_range = match aa_member_range(manifest, "constants") {
        Some(found) => found,
        None => return false,
    };
    let constants = &manifest[constants_range.0..constants_range.1];

    let mut bank_order: Vec<usize> = Vec::new();
    match aa_member_range(audio, "programBanks") {
        Some(found) => {
            let banks = &audio[found.0..found.1];
            if !aa_is_array(banks) {
                return false;
            }
            let bank_count = json::jq_array_count(banks);
            let mut bank_index = 0usize;
            while bank_index < bank_count {
                let item = match json::jq_array_item(banks, bank_index) {
                    Some(found) => found,
                    None => return false,
                };
                let at = bank_order.len();
                bank_order.resize(at + 1, 0usize);
                bank_order[at] = json::jq_number(&banks[item.0..item.1]) as usize;
                bank_index += 1;
            }
        }
        None => {
            bank_order.resize(3, 0usize);
            bank_order[0] = 2usize;
            bank_order[1] = 8usize;
            bank_order[2] = 31usize;
        }
    }

    let mut program_bytes: Vec<u8> = Vec::new();
    let mut bank_index = 0usize;
    while bank_index < bank_order.len() {
        let bank = bank_order[bank_index];
        let start = match aa_offset(bank, 0x4000) {
            Some(found) => found,
            None => return false,
        };
        if start > rom_data.len() || rom_data.len() - start < 0x4000 {
            return false;
        }
        let chunk = rom::rom_slice(rom_data, bank, 0x4000, 0x4000);
        let mut at = 0usize;
        while at < 0x4000 {
            program_bytes.push(chunk[at]);
            at += 1;
        }
        bank_index += 1;
    }
    if !cache::cache_write(
        save_grant,
        "assets/generated/audio/programs.bin",
        program_bytes.as_slice(),
    ) {
        return false;
    }

    let pika_count = match aa_symbol(manifest, "PikachuCriesPointerTable") {
        Some((pointer_bank, pointer_address)) => {
            match aa_write_pika_wavs(save_grant, rom_data, pointer_bank, pointer_address) {
                Some(found) => Some(found),
                None => return false,
            }
        }
        None => None,
    };

    let music_range = match aa_member_range(audio, "musicHeaders") {
        Some(found) => found,
        None => return false,
    };
    if !aa_is_object(&audio[music_range.0..music_range.1]) {
        return false;
    }
    let songs_json = aa_copy_json(&audio[music_range.0..music_range.1]);
    let sfx_range = match aa_member_range(audio, "sfxHeaders") {
        Some(found) => found,
        None => return false,
    };
    if !aa_is_object(&audio[sfx_range.0..sfx_range.1]) {
        return false;
    }
    let sfx_json = aa_copy_json(&audio[sfx_range.0..sfx_range.1]);
    let cry_headers_range = match aa_member_range(audio, "cryHeaders") {
        Some(found) => found,
        None => return false,
    };
    let cry_headers = &audio[cry_headers_range.0..cry_headers_range.1];
    if !aa_is_object(cry_headers) {
        return false;
    }
    let cry_data_range = match aa_member_range(audio, "cryData") {
        Some(found) => found,
        None => return false,
    };
    let cry_data = &audio[cry_data_range.0..cry_data_range.1];
    let cry_bank = match aa_number_member(cry_data, "bank") {
        Some(found) => found,
        None => return false,
    };
    let cry_address = match aa_number_member(cry_data, "address") {
        Some(found) => found,
        None => return false,
    };
    let species_range = match aa_member_range(constants, "speciesOrder") {
        Some(found) => found,
        None => return false,
    };
    let species_order = &constants[species_range.0..species_range.1];
    if !aa_is_array(species_order) {
        return false;
    }

    let species_count = json::jq_array_count(species_order);
    let mut cry_names: Vec<String> = Vec::with_capacity(species_count);
    cry_names.resize(species_count, String::new());
    let mut cry_values: Vec<String> = Vec::with_capacity(species_count);
    cry_values.resize(species_count, String::new());
    let mut cry_len = 0usize;
    let mut species_index = 0usize;
    while species_index < species_count {
        let item = match json::jq_array_item(species_order, species_index) {
            Some(found) => found,
            None => return false,
        };
        let species = json::jq_string_value(&species_order[item.0..item.1]);
        let skip = aa_starts_with(species.as_str(), "MISSINGNO")
            || aa_starts_with(species.as_str(), "UNUSED");
        if !skip {
            let row = match aa_rom_bytes(rom_data, cry_bank, cry_address + species_index * 3, 3) {
                Some(found) => found,
                None => return false,
            };
            let mut entry = json_build::jb_object_begin();
            let header_key = json_build::jb_number(row[0] as usize);
            match aa_member_range(cry_headers, header_key.as_str()) {
                Some(header_range) => {
                    let header_json =
                        aa_copy_json(&cry_headers[header_range.0..header_range.1]);
                    json_build::jb_object_add(&mut entry, "header", &header_json);
                }
                None => {}
            }
            json_build::jb_object_add(
                &mut entry,
                "pitch",
                &json_build::jb_number(row[1] as usize),
            );
            json_build::jb_object_add(
                &mut entry,
                "length",
                &json_build::jb_number(row[2] as usize),
            );
            json_build::jb_object_end(&mut entry);
            let mut found_at = cry_len;
            let mut seen = false;
            let mut prior = 0usize;
            while prior < cry_len {
                if cry_names[prior] == species {
                    found_at = prior;
                    seen = true;
                    break;
                }
                prior += 1;
            }
            if seen {
                cry_values[found_at] = entry;
            } else {
                if cry_len >= species_count {
                    return false;
                }
                cry_names[cry_len] = species.clone();
                cry_values[cry_len] = entry;
                cry_len += 1;
            }
        }
        species_index += 1;
    }
    let mut cries_json = json_build::jb_object_begin();
    let mut cry_index = 0usize;
    while cry_index < cry_len {
        json_build::jb_object_add(
            &mut cries_json,
            cry_names[cry_index].as_str(),
            &cry_values[cry_index],
        );
        cry_index += 1;
    }
    json_build::jb_object_end(&mut cries_json);

    let bank_order_json = json_build::jb_array_of_numbers(&bank_order);
    let mut out_table = json_build::jb_object_begin();
    let keys = json::jq_object_keys(audio);
    let mut key_index = 0usize;
    while key_index < keys.len() {
        let key = keys[key_index].as_str();
        if key == "pikaCries"
            || key == "runtime"
            || key == "programFile"
            || key == "bankOrder"
            || key == "songs"
            || key == "sfx"
            || key == "cries"
            || key == "source"
        {
            key_index += 1;
            continue;
        }
        let found = match aa_member_range(audio, key) {
            Some(found) => found,
            None => return false,
        };
        let copied = aa_copy_json(&audio[found.0..found.1]);
        json_build::jb_object_add(&mut out_table, key, &copied);
        key_index += 1;
    }
    match pika_count {
        Some(count) => {
            json_build::jb_object_add(
                &mut out_table,
                "pikaCries",
                &json_build::jb_number(count),
            );
        }
        None => {}
    }
    json_build::jb_object_add(&mut out_table, "runtime", &json_build::jb_boolean(true));
    json_build::jb_object_add(
        &mut out_table,
        "programFile",
        &json_build::jb_string("assets/generated/audio/programs.bin"),
    );
    json_build::jb_object_add(&mut out_table, "bankOrder", &bank_order_json);
    json_build::jb_object_add(&mut out_table, "songs", &songs_json);
    json_build::jb_object_add(&mut out_table, "sfx", &sfx_json);
    json_build::jb_object_add(&mut out_table, "cries", &cries_json);
    json_build::jb_object_add(
        &mut out_table,
        "source",
        &json_build::jb_string("canonical Pokemon Red ROM sound programs"),
    );
    json_build::jb_object_end(&mut out_table);
    let lua_text = lua_writer::jw_encode_json(out_table.as_bytes());
    cache::cache_write(save_grant, "data/generated/audio.lua", lua_text.as_bytes())
}

// Interface artwork stage ported from gen1recomp's RomExtractor.lua and
// PikachuPicExtractor.lua. All generated paths mirror the Lua `save` helper.
// Lua progress `tick()` calls are omitted because this entry point returns
// only a success flag. 1bpp decoding goes through image_decode_1bpp so the
// original white/unfilled RGB values are preserved.


fn fd_member_range(bytes: &[u8], wanted: &str) -> Option<(usize, usize)> {
    json::jq_member_range(bytes, wanted)
}

fn fd_member_field(bytes: &[u8], key: &str) -> Option<(usize, usize)> {
    fd_member_range(bytes, key)
}

fn fd_symbol(manifest: &[u8], name: &str) -> Option<(usize, usize)> {
    let (symbols_start, symbols_end) = fd_member_range(manifest, "symbols")?;
    let entry = &manifest[symbols_start..symbols_end];
    let (start, end) = fd_member_range(entry, name)?;
    let field = &entry[start..end];
    let bank_item = json::jq_array_item(field, 0)?;
    let address_item = json::jq_array_item(field, 1)?;
    let bank_value = json::jq_number(&field[bank_item.0..bank_item.1]);
    let address_value = json::jq_number(&field[address_item.0..address_item.1]);
    if bank_value < 0 || address_value < 0 {
        return None;
    }
    Some((bank_value as usize, address_value as usize))
}

fn fd_string_member(bytes: &[u8], key: &str) -> Option<String> {
    let found = fd_member_field(bytes, key)?;
    Some(json::jq_string_value(&bytes[found.0..found.1]))
}

fn fd_number_member(bytes: &[u8], key: &str) -> Option<usize> {
    let found = fd_member_field(bytes, key)?;
    let parsed = json::jq_number(&bytes[found.0..found.1]);
    if parsed < 0 {
        None
    } else {
        Some(parsed as usize)
    }
}

fn fd_array_strings(bytes: &[u8]) -> Vec<String> {
    let count = json::jq_array_count(bytes);
    let mut out = Vec::with_capacity(count);
    out.resize(count, String::new());
    let mut index = 0usize;
    while index < count {
        if let Some((start, end)) = json::jq_array_item(bytes, index) {
            out[index] = json::jq_string_value(&bytes[start..end]);
        }
        index += 1;
    }
    out
}

fn fd_array_string_at(bytes: &[u8], index: usize) -> Option<String> {
    let item = json::jq_array_item(bytes, index)?;
    Some(json::jq_string_value(&bytes[item.0..item.1]))
}

fn fd_hex_padded(value: usize, width: usize) -> String {
    let digits = b"0123456789ABCDEF";
    let mut reversed = [0u8; 16];
    let mut count = 0usize;
    let mut remaining = value;
    while remaining > 0 && count < reversed.len() {
        reversed[count] = digits[remaining % 16];
        remaining /= 16;
        count += 1;
    }
    while count < width && count < reversed.len() {
        reversed[count] = b'0';
        count += 1;
    }
    let mut out = String::new();
    let mut index = count;
    while index > 0 {
        index -= 1;
        let mut buffer = [0u8; 4];
        out.push_str((reversed[index] as char).encode_utf8(&mut buffer));
    }
    out
}

fn fd_parse_usize_string(source: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut parsed = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] < b'0' || bytes[index] > b'9' {
            return None;
        }
        parsed = parsed * 10 + (bytes[index] - b'0') as usize;
        index += 1;
    }
    Some(parsed)
}

fn fd_asset_path(relative: &str) -> String {
    let mut out = String::from("assets/generated/");
    out.push_str(relative);
    out
}

fn fd_save_pixels(
    save_grant: u64,
    relative: &str,
    pixels: &[u8],
    width: usize,
    height: usize,
) -> bool {
    let path = fd_asset_path(relative);
    image::image_write_pixels(save_grant, path.as_str(), pixels, width, height)
}

fn fd_save_raw_2bpp(
    save_grant: u64,
    relative: &str,
    raw: &[u8],
    width: usize,
    height: usize,
) -> bool {
    let path = fd_asset_path(relative);
    image::image_write_2bpp(save_grant, path.as_str(), raw, width, height)
}

fn fd_blank(width: usize, height: usize, r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    image::image_blank_rgba(width, height, r, g, b, a)
}

fn fd_blit(
    target: &mut [u8],
    target_width: usize,
    source: &[u8],
    source_width: usize,
    target_x: usize,
    target_y: usize,
    source_x: usize,
    source_y: usize,
    width: usize,
    height: usize,
    flip_x: bool,
) {
    image::image_blit(
        target,
        target_width,
        source,
        source_width,
        target_x,
        target_y,
        source_x,
        source_y,
        width,
        height,
        flip_x,
    );
}

fn fd_decode_1bpp(raw: &[u8], width: usize, height: usize, transparent: bool) -> Vec<u8> {
    image::image_decode_1bpp(raw, width, height, transparent)
}

fn fd_columns_to_rows(raw: &[u8], tiles_wide: usize, tiles_high: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    out.resize(raw.len(), 0u8);
    let mut y = 0usize;
    while y < tiles_high {
        let mut x = 0usize;
        while x < tiles_wide {
            let source = (x * tiles_high + y) * 16;
            let target = (y * tiles_wide + x) * 16;
            let mut offset = 0usize;
            while offset < 16 {
                if source + offset < raw.len() && target + offset < out.len() {
                    out[target + offset] = raw[source + offset];
                }
                offset += 1;
            }
            x += 1;
        }
        y += 1;
    }
    out
}

fn fd_raw_2bpp(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
    label: &str,
    width: usize,
    height: usize,
    relative: &str,
    stored_length: Option<usize>,
    columns: bool,
    transparent: bool,
    matte: bool,
) -> Option<Vec<u8>> {
    let (bank, address) = fd_symbol(manifest, label)?;
    let expected = width * height / 4;
    let length = match stored_length {
        Some(found) => found,
        None => expected,
    };
    let mut raw = rom::rom_slice(rom_data, bank, address, length);
    if raw.len() < expected {
        raw.resize(expected, 0u8);
    }
    if columns {
        raw = fd_columns_to_rows(&raw, width / 8, height / 8);
    }
    let mut pixels = image::image_decode_2bpp(&raw, width, height, transparent);
    if matte {
        image::image_matte_color0(&mut pixels, width, height);
    }
    if !fd_save_pixels(save_grant, relative, &pixels, width, height) {
        return None;
    }
    Some(pixels)
}

fn fd_raw_1bpp(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
    label: &str,
    width: usize,
    height: usize,
    relative: &str,
    transparent: bool,
) -> Option<Vec<u8>> {
    let (bank, address) = fd_symbol(manifest, label)?;
    let raw = rom::rom_slice(rom_data, bank, address, width * height / 8);
    let pixels = fd_decode_1bpp(&raw, width, height, transparent);
    if !fd_save_pixels(save_grant, relative, &pixels, width, height) {
        return None;
    }
    Some(pixels)
}

fn fd_write_compressed_pic(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
    label: &str,
    relative: &str,
) -> Option<usize> {
    let (bank, address) = fd_symbol(manifest, label)?;
    if address >= 0x8000 {
        return None;
    }
    let compressed = rom::rom_slice(rom_data, bank, address, 0x8000 - address);
    let (raw, width) = rom::rom_decompress_pic(&compressed)?;
    let side = width * 8;
    let mut pixels = image::image_decode_2bpp(&raw, side, side, false);
    image::image_matte_color0(&mut pixels, side, side);
    let path = fd_asset_path(relative);
    if !image::image_write_pixels(save_grant, path.as_str(), &pixels, side, side) {
        return None;
    }
    Some(width)
}

struct ExJsonOverride {
    key: String,
    fragment: String,
    remove: bool,
}

fn fd_json_override(key: &str, fragment: String) -> ExJsonOverride {
    ExJsonOverride {
        key: String::from(key),
        fragment: fragment,
        remove: false,
    }
}

fn fd_json_remove(key: &str) -> ExJsonOverride {
    ExJsonOverride {
        key: String::from(key),
        fragment: String::new(),
        remove: true,
    }
}

fn fd_object_add_raw(out: &mut String, key: &str, raw: &[u8]) {
    if out.len() > 1 {
        out.push(',');
    }
    json_build::jb_quote(key, out);
    out.push(':');
    json::jq_write_utf8(out, raw);
}

fn fd_object_add_index_raw(out: &mut String, index: usize, raw: &[u8]) {
    if out.len() > 1 {
        out.push(',');
    }
    let mut marker = String::from("#");
    marker.push_str(&json_build::jb_number(index));
    json_build::jb_quote(marker.as_str(), out);
    out.push(':');
    json::jq_write_utf8(out, raw);
}

fn fd_patch_object(base: &[u8], overrides: &[ExJsonOverride]) -> String {
    let mut out = json_build::jb_object_begin();
    let keys = json::jq_object_keys(base);
    let mut index = 0usize;
    while index < keys.len() {
        let key = keys[index].as_str();
        let mut override_index = 0usize;
        let mut found = false;
        let mut remove = false;
        let mut fragment = String::new();
        while override_index < overrides.len() {
            if overrides[override_index].key == key {
                found = true;
                remove = overrides[override_index].remove;
                fragment = overrides[override_index].fragment.clone();
                break;
            }
            override_index += 1;
        }
        if !remove {
            if found {
                json_build::jb_object_add(&mut out, key, &fragment);
            } else if let Some((start, end)) = fd_member_field(base, key) {
                fd_object_add_raw(&mut out, key, &base[start..end]);
            }
        }
        index += 1;
    }
    let mut override_index = 0usize;
    while override_index < overrides.len() {
        let mut present = false;
        let mut key_index = 0usize;
        while key_index < keys.len() {
            if keys[key_index] == overrides[override_index].key {
                present = true;
                break;
            }
            key_index += 1;
        }
        if !present && !overrides[override_index].remove {
            json_build::jb_object_add(
                &mut out,
                overrides[override_index].key.as_str(),
                &overrides[override_index].fragment,
            );
        }
        override_index += 1;
    }
    json_build::jb_object_end(&mut out);
    out
}

fn fd_sheet_tiles(
    manifest: &[u8],
    rom_data: &[u8],
    label: &str,
    count: usize,
    transparent: bool,
) -> Option<Vec<Vec<u8>>> {
    let (bank, address) = fd_symbol(manifest, label)?;
    let raw = rom::rom_slice(rom_data, bank, address, count * 16);
    let mut tiles = Vec::with_capacity(count);
    tiles.resize(count, Vec::new());
    let mut index = 0usize;
    while index < count {
        let one = &raw[index * 16..index * 16 + 16];
        tiles[index] = image::image_decode_2bpp(one, 8, 8, transparent);
        index += 1;
    }
    Some(tiles)
}

fn fd_map_cells(
    rom_data: &[u8],
    bank: usize,
    address: usize,
    cols: usize,
    rows: usize,
) -> Option<(Vec<usize>, usize)> {
    let ids = rom::rom_slice(rom_data, bank, address, cols * rows);
    let mut cells = Vec::with_capacity((ids.len() + 8) * 3);
    cells.resize((ids.len() + 8) * 3, 0usize);
    let mut index = 0usize;
    while index < ids.len() {
        cells[index * 3] = ids[index] as usize;
        cells[index * 3 + 1] = index % cols;
        cells[index * 3 + 2] = index / cols;
        index += 1;
    }
    Some((cells, ids.len()))
}

fn fd_compose_tiles(
    cols: usize,
    rows: usize,
    cells: &[usize],
    logo: &[Vec<u8>],
    corner: &[Vec<u8>],
    bg: &[Vec<u8>],
    ob: &[Vec<u8>],
) -> Vec<u8> {
    let mut pose = fd_blank(cols * 8, rows * 8, 255, 255, 255, 0);
    let mut index = 0usize;
    while index < cells.len() {
        let cell_id = cells[index];
        let cell_col = cells[index + 1];
        let cell_row = cells[index + 2];
        let selected: Option<&Vec<u8>> = if cell_id < 0x80 {
            logo.get(cell_id)
        } else if cell_id < 0xf0 {
            bg.get(cell_id - 0x80)
        } else if cell_id < 0xfd {
            ob.get(cell_id - 0xf0)
        } else {
            corner.get(cell_id - 0xfd)
        };
        if let Some(tile_img) = selected {
            fd_blit(
                &mut pose,
                cols * 8,
                tile_img,
                8,
                cell_col * 8,
                cell_row * 8,
                0,
                0,
                8,
                8,
                false,
            );
        }
        index += 3;
    }
    pose
}

fn fd_apply_title_obp0(pixels: &mut [u8]) {
    let mut index = 0usize;
    while index + 3 < pixels.len() {
        if pixels[index + 3] != 0 {
            let delta = if pixels[index] >= 170 {
                pixels[index] - 170
            } else {
                170 - pixels[index]
            };
            if delta <= 5 {
                pixels[index] = 255;
                pixels[index + 1] = 255;
                pixels[index + 2] = 255;
                pixels[index + 3] = 255;
            }
        }
        index += 4;
    }
}

fn fd_blit_sprite_alpha(
    target: &mut [u8],
    target_width: usize,
    target_height: usize,
    source: &[u8],
    target_x: usize,
    target_y: usize,
    flip_x: bool,
) {
    let mut y = 0usize;
    while y < 8 {
        let mut x = 0usize;
        while x < 8 {
            let source_x = if flip_x { 7 - x } else { x };
            let from = (y * 8 + source_x) * 4;
            if target_x + x < target_width && target_y + y < target_height {
                if source[from + 3] != 0 {
                    let to = ((target_y + y) * target_width + target_x + x) * 4;
                    let mut channel = 0usize;
                    while channel < 4 {
                        target[to + channel] = source[from + channel];
                        channel += 1;
                    }
                }
            }
            x += 1;
        }
        y += 1;
    }
}

fn fd_extract_yellow_title_art(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
) -> bool {
    if fd_symbol(manifest, "TitlePikachuBGGraphics").is_none() {
        return true;
    }
    let ex_raw_bg_name = "TitlePikachuBGGraphics";
    let ex_raw_ob_name = "TitlePikachuOBGraphics";
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        ex_raw_bg_name,
        128,
        32,
        "title/pikachu_bg.png",
        None,
        false,
        true,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        ex_raw_ob_name,
        96,
        8,
        "title/pikachu_ob.png",
        None,
        false,
        true,
        false,
    )
    .is_none()
    {
        return false;
    }

    let logo = match fd_sheet_tiles(manifest, rom_data, "PokemonLogoGraphics", 115, false) {
        Some(found) => found,
        None => return false,
    };
    let corner = match fd_sheet_tiles(manifest, rom_data, "PokemonLogoCornerGraphics", 3, false) {
        Some(found) => found,
        None => return false,
    };
    let bg = match fd_sheet_tiles(manifest, rom_data, "TitlePikachuBGGraphics", 64, false) {
        Some(found) => found,
        None => return false,
    };
    let ob = match fd_sheet_tiles(manifest, rom_data, "TitlePikachuOBGraphics", 12, false) {
        Some(found) => found,
        None => return false,
    };
    let ob_clear = match fd_sheet_tiles(manifest, rom_data, "TitlePikachuOBGraphics", 12, true) {
        Some(found) => found,
        None => return false,
    };
    let mut eye_ob = Vec::with_capacity(ob_clear.len());
    eye_ob.resize(ob_clear.len(), Vec::new());
    let mut ob_index = 0usize;
    while ob_index < ob_clear.len() {
        let mut copy = fd_blank(8, 8, 0, 0, 0, 0);
        fd_blit(&mut copy, 8, &ob_clear[ob_index], 8, 0, 0, 0, 0, 8, 8, false);
        fd_apply_title_obp0(&mut copy);
        eye_ob[ob_index] = copy;
        ob_index += 1;
    }

    let (logo_bank, logo_address) = match fd_symbol(manifest, "TitleScreenPokemonLogoTilemap") {
        Some(found) => found,
        None => return false,
    };
    let (logo_cells, logo_cell_count) =
        match fd_map_cells(rom_data, logo_bank, logo_address, 16, 7) {
            Some(found) => found,
            None => return false,
        };
    let logo_pose = fd_compose_tiles(16, 7, &logo_cells[..logo_cell_count * 3], &logo, &corner, &bg, &ob);
    if !fd_save_pixels(save_grant, "title/pokemon_logo.png", &logo_pose, 128, 56) {
        return false;
    }

    let (bubble_bank, bubble_address) = match fd_symbol(manifest, "TitleScreenPikaBubbleTilemap") {
        Some(found) => found,
        None => return false,
    };
    let (mut bubble_cells, mut bubble_cell_count) =
        match fd_map_cells(rom_data, bubble_bank, bubble_address, 7, 4) {
            Some(found) => found,
            None => return false,
        };
    bubble_cells[bubble_cell_count * 3] = 0x64;
    bubble_cells[bubble_cell_count * 3 + 1] = 3;
    bubble_cells[bubble_cell_count * 3 + 2] = 4;
    bubble_cell_count += 1;
    bubble_cells[bubble_cell_count * 3] = 0x65;
    bubble_cells[bubble_cell_count * 3 + 1] = 4;
    bubble_cells[bubble_cell_count * 3 + 2] = 4;
    bubble_cell_count += 1;
    let mut bubble_pose = fd_compose_tiles(
        7,
        5,
        &bubble_cells[..bubble_cell_count * 3],
        &logo,
        &corner,
        &bg,
        &ob,
    );
    image::image_matte_color0(&mut bubble_pose, 56, 40);
    if !fd_save_pixels(save_grant, "title/pika_bubble.png", &bubble_pose, 56, 40) {
        return false;
    }

    let (pika_bank, pika_address) = match fd_symbol(manifest, "TitleScreenPikachuTilemap") {
        Some(found) => found,
        None => return false,
    };
    let (mut pika_cells, mut pika_cell_count) =
        match fd_map_cells(rom_data, pika_bank, pika_address, 12, 9) {
            Some(found) => found,
            None => return false,
        };
    pika_cells[pika_cell_count * 3] = 0x96;
    pika_cells[pika_cell_count * 3 + 1] = 12;
    pika_cells[pika_cell_count * 3 + 2] = 2;
    pika_cell_count += 1;
    pika_cells[pika_cell_count * 3] = 0x9d;
    pika_cells[pika_cell_count * 3 + 1] = 12;
    pika_cells[pika_cell_count * 3 + 2] = 3;
    pika_cell_count += 1;
    pika_cells[pika_cell_count * 3] = 0xa7;
    pika_cells[pika_cell_count * 3 + 1] = 12;
    pika_cells[pika_cell_count * 3 + 2] = 4;
    pika_cell_count += 1;
    pika_cells[pika_cell_count * 3] = 0xb1;
    pika_cells[pika_cell_count * 3 + 1] = 12;
    pika_cells[pika_cell_count * 3 + 2] = 5;
    pika_cell_count += 1;
    let mut pikachu = fd_compose_tiles(
        13,
        9,
        &pika_cells[..pika_cell_count * 3],
        &logo,
        &corner,
        &bg,
        &ob,
    );
    image::image_matte_color0(&mut pikachu, 104, 72);

    let ex_eye_layout: [(usize, usize, usize, bool); 8] = [
        (2, 24, 16, true),
        (1, 32, 16, true),
        (4, 24, 24, true),
        (3, 32, 24, true),
        (1, 56, 16, false),
        (2, 64, 16, false),
        (3, 56, 24, false),
        (4, 64, 24, false),
    ];
    let mut half_overlay = fd_blank(48, 16, 255, 255, 255, 0);
    fd_blit(&mut half_overlay, 48, &pikachu, 104, 0, 0, 24, 16, 48, 16, false);
    let mut closed_overlay = fd_blank(48, 16, 255, 255, 255, 0);
    fd_blit(&mut closed_overlay, 48, &pikachu, 104, 0, 0, 24, 16, 48, 16, false);
    let mut eye_index = 0usize;
    while eye_index < ex_eye_layout.len() {
        let eye = ex_eye_layout[eye_index];
        if eye.0 + 7 >= eye_ob.len() {
            return false;
        }
        fd_blit_sprite_alpha(
            &mut half_overlay,
            48,
            16,
            &eye_ob[3 + eye.0],
            eye.1 - 24,
            eye.2 - 16,
            eye.3,
        );
        fd_blit_sprite_alpha(
            &mut closed_overlay,
            48,
            16,
            &eye_ob[7 + eye.0],
            eye.1 - 24,
            eye.2 - 16,
            eye.3,
        );
        eye_index += 1;
    }
    eye_index = 0usize;
    while eye_index < ex_eye_layout.len() {
        let eye = ex_eye_layout[eye_index];
        if eye.0 == 0 || eye.0 > eye_ob.len() {
            return false;
        }
        fd_blit_sprite_alpha(&mut pikachu, 104, 72, &eye_ob[eye.0 - 1], eye.1, eye.2, eye.3);
        eye_index += 1;
    }
    if !fd_save_pixels(save_grant, "title/pikachu.png", &pikachu, 104, 72) {
        return false;
    }
    if !fd_save_pixels(save_grant, "title/eyes_half.png", &half_overlay, 48, 16) {
        return false;
    }
    if !fd_save_pixels(save_grant, "title/eyes_closed.png", &closed_overlay, 48, 16) {
        return false;
    }
    true
}

struct ExIntroSprite {
    dy: i32,
    dx: i32,
    rel: usize,
    flip_x: bool,
}

fn fd_blit_intro_tile(
    target: &mut [u8],
    target_width: usize,
    target_height: usize,
    source: &[u8],
    target_x: i32,
    target_y: i32,
    flip_x: bool,
) {
    let mut y = 0i32;
    while y < 8 {
        let mut x = 0i32;
        while x < 8 {
            let source_x = if flip_x { 7 - x } else { x };
            let pixel_x = target_x + x;
            let pixel_y = target_y + y;
            if pixel_x >= 0 && pixel_y >= 0 {
                let to_x = pixel_x as usize;
                let to_y = pixel_y as usize;
                if to_x < target_width && to_y < target_height {
                    let from = (y as usize * 8 + source_x as usize) * 4;
                    if source[from + 3] != 0 {
                        let to = (to_y * target_width + to_x) * 4;
                        let mut channel = 0usize;
                        while channel < 4 {
                            target[to + channel] = source[from + channel];
                            channel += 1;
                        }
                    }
                }
            }
            x += 1;
        }
        y += 1;
    }
}

fn fd_extract_surfing_title_art(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
) -> bool {
    if fd_symbol(manifest, "SurfingPikachu1Graphics3").is_none() {
        return true;
    }
    if fd_symbol(manifest, "SurfingMinigame_BeachIntroTilemap").is_none() {
        return true;
    }
    let ex_names: [&str; 4] = [
        "SurfingMinigame_BeachIntroTilemap",
        "SurfingMinigame_UseControlPadTilemap",
        "SurfingMinigame_ToSurfRadTilemap",
        "SurfingMinigame_TitleTilemap",
    ];
    let mut ex_locations: [(usize, usize); 4] = [(0, 0); 4];
    let mut name_index = 0usize;
    while name_index < ex_names.len() {
        match fd_symbol(manifest, ex_names[name_index]) {
            Some(found) => ex_locations[name_index] = found,
            None => return false,
        }
        name_index += 1;
    }
    let beach_bytes = rom::rom_slice(rom_data, ex_locations[0].0, ex_locations[0].1, 12 * 20);
    let use_ctrl_bytes = rom::rom_slice(rom_data, ex_locations[1].0, ex_locations[1].1, 15);
    let to_surf_bytes = rom::rom_slice(rom_data, ex_locations[2].0, ex_locations[2].1, 13);
    let title_map_bytes = rom::rom_slice(rom_data, ex_locations[3].0, ex_locations[3].1, 6 * 12);

    let mut screen = Vec::with_capacity(20 * 18);
    screen.resize(20 * 18, 0xffusize);
    let mut index = 0usize;
    while index < beach_bytes.len() {
        screen[6 * 20 + index] = beach_bytes[index] as usize;
        index += 1;
    }
    let mut row = 0usize;
    while row < 6 {
        let mut col = 0usize;
        while col < 12 {
            screen[row * 20 + 4 + col] = title_map_bytes[row * 12 + col] as usize;
            col += 1;
        }
        row += 1;
    }
    row = 0usize;
    while row < 3 {
        let mut col = 0usize;
        while col < 15 {
            screen[(7 + row) * 20 + 3 + col] = 0xff;
            col += 1;
        }
        row += 1;
    }
    index = 0usize;
    while index < use_ctrl_bytes.len() {
        screen[7 * 20 + 3 + index] = use_ctrl_bytes[index] as usize;
        index += 1;
    }
    index = 0usize;
    while index < to_surf_bytes.len() {
        screen[9 * 20 + 4 + index] = to_surf_bytes[index] as usize;
        index += 1;
    }

    let (gfx_bank, gfx_address) = match fd_symbol(manifest, "SurfingPikachu1Graphics3") {
        Some(found) => found,
        None => return false,
    };
    let raw_gfx = rom::rom_slice(rom_data, gfx_bank, gfx_address, 144 * 16);
    let mut tiles = Vec::with_capacity(144);
    tiles.resize(144, Vec::new());
    let mut tile_index = 0usize;
    while tile_index < 144 {
        let one = &raw_gfx[tile_index * 16..tile_index * 16 + 16];
        tiles[tile_index] = image::image_decode_2bpp(one, 8, 8, false);
        tile_index += 1;
    }
    let blank_tile = fd_blank(8, 8, 255, 255, 255, 255);
    let mut title_bg = fd_blank(160, 144, 255, 255, 255, 255);
    row = 0usize;
    while row < 18 {
        let mut col = 0usize;
        while col < 20 {
            let tile_id = screen[row * 20 + col];
            let selected: &Vec<u8> = if tile_id == 0xff {
                &blank_tile
            } else {
                let lookup = if tile_id >= 0x80 {
                    tile_id - 0x80 + 1
                } else {
                    128 + tile_id + 1
                };
                if lookup >= 1 && lookup <= 144 {
                    &tiles[lookup - 1]
                } else {
                    &blank_tile
                }
            };
            fd_blit(
                &mut title_bg,
                160,
                selected,
                8,
                col * 8,
                row * 8,
                0,
                0,
                8,
                8,
                false,
            );
            col += 1;
        }
        row += 1;
    }
    if !fd_save_pixels(save_grant, "minigame/title_bg.png", &title_bg, 160, 144) {
        return false;
    }

    let ex_intro_sprites: [ExIntroSprite; 12] = [
        ExIntroSprite { dy: -12, dx: -16, rel: 0x03, flip_x: true },
        ExIntroSprite { dy: -12, dx: -8, rel: 0x02, flip_x: true },
        ExIntroSprite { dy: -12, dx: 0, rel: 0x01, flip_x: true },
        ExIntroSprite { dy: -12, dx: 8, rel: 0x00, flip_x: true },
        ExIntroSprite { dy: -4, dx: -16, rel: 0x13, flip_x: true },
        ExIntroSprite { dy: -4, dx: -8, rel: 0x12, flip_x: true },
        ExIntroSprite { dy: -4, dx: 0, rel: 0x11, flip_x: true },
        ExIntroSprite { dy: -4, dx: 8, rel: 0x10, flip_x: true },
        ExIntroSprite { dy: 4, dx: -16, rel: 0x23, flip_x: true },
        ExIntroSprite { dy: 4, dx: -8, rel: 0x22, flip_x: true },
        ExIntroSprite { dy: 4, dx: 0, rel: 0x21, flip_x: true },
        ExIntroSprite { dy: 4, dx: 8, rel: 0x20, flip_x: true },
    ];
    let mut frame_number = 0usize;
    while frame_number < 4 {
        let mut pose = fd_blank(32, 24, 255, 255, 255, 0);
        let sheet_base = frame_number * 4;
        let mut sprite_index = 0usize;
        while sprite_index < ex_intro_sprites.len() {
            let sprite = &ex_intro_sprites[sprite_index];
            let tile_at = sheet_base + sprite.rel;
            if tile_at < tiles.len() {
                let flip_offset = if sprite.flip_x { 8 } else { 0 };
                let target_x = 16 + sprite.dx + flip_offset as i32;
                let target_y = 12 + sprite.dy;
                fd_blit_intro_tile(
                    &mut pose,
                    32,
                    24,
                    &tiles[tile_at],
                    target_x,
                    target_y,
                    sprite.flip_x,
                );
            }
            sprite_index += 1;
        }
        let mut relative = String::from("minigame/intro_pika_");
        relative.push_str(&json_build::jb_number(frame_number));
        relative.push_str(".png");
        if !fd_save_pixels(save_grant, relative.as_str(), &pose, 32, 24) {
            return false;
        }
        frame_number += 1;
    }
    true
}

fn fd_trade_tile_x(id: usize) -> Option<usize> {
    if id < 0x31 || id >= 0x31 + 49 {
        None
    } else {
        Some((id - 0x31) * 8)
    }
}

fn fd_extract_trade_art(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> Option<String> {
    let (gfx_bank, gfx_address) = fd_symbol(manifest, "TradingAnimationGraphics")?;
    let atlas_raw = rom::rom_slice(rom_data, gfx_bank, gfx_address, 49 * 16);
    let atlas = image::image_decode_2bpp(&atlas_raw, 49 * 8, 8, false);

    let ex_plates: [(&str, usize, usize, &str, bool); 2] = [
        ("GameBoyTiles", 6, 8, "trade/game_boy.png", true),
        ("LinkCableTiles", 12, 3, "trade/open_cable.png", false),
    ];
    let mut plate_index = 0usize;
    while plate_index < ex_plates.len() {
        let spec = ex_plates[plate_index];
        let (map_bank, map_address) = fd_symbol(manifest, spec.0)?;
        let ids = rom::rom_slice(rom_data, map_bank, map_address, spec.1 * spec.2);
        let mut plate = fd_blank(spec.1 * 8, spec.2 * 8, 255, 255, 255, 255);
        let mut index = 0usize;
        while index < ids.len() {
            let source_x = fd_trade_tile_x(ids[index] as usize)?;
            fd_blit(
                &mut plate,
                spec.1 * 8,
                &atlas,
                49 * 8,
                (index % spec.1) * 8,
                (index / spec.1) * 8,
                source_x,
                0,
                8,
                8,
                false,
            );
            index += 1;
        }
        if spec.4 {
            image::image_matte_color0(&mut plate, spec.1 * 8, spec.2 * 8);
        }
        if !fd_save_pixels(save_grant, spec.3, &plate, spec.1 * 8, spec.2 * 8) {
            return None;
        }
        plate_index += 1;
    }

    let ex_small_tiles: [(usize, &str); 5] = [
        (0x5d, "cable_conn"),
        (0x5e, "cable_seg"),
        (0x5f, "cable_corner"),
        (0x60, "cable_end"),
        (0x61, "cable_vert"),
    ];
    let mut small_index = 0usize;
    while small_index < ex_small_tiles.len() {
        let spec = ex_small_tiles[small_index];
        let source_x = fd_trade_tile_x(spec.0)?;
        let mut tile_img = fd_blank(8, 8, 255, 255, 255, 255);
        fd_blit(&mut tile_img, 8, &atlas, 49 * 8, 0, 0, source_x, 0, 8, 8, false);
        let mut relative = String::from("trade/");
        relative.push_str(spec.1);
        relative.push_str(".png");
        if !fd_save_pixels(save_grant, relative.as_str(), &tile_img, 8, 8) {
            return None;
        }
        small_index += 1;
    }

    let source_x = fd_trade_tile_x(0x5e)?;
    let mut horizontal = fd_blank(160, 8, 255, 255, 255, 255);
    let mut column = 0usize;
    while column < 20 {
        fd_blit(
            &mut horizontal,
            160,
            &atlas,
            49 * 8,
            column * 8,
            0,
            source_x,
            0,
            8,
            8,
            false,
        );
        column += 1;
    }
    if !fd_save_pixels(save_grant, "trade/cable_horiz.png", &horizontal, 160, 8) {
        return None;
    }

    let (ball_bank, ball_address) = fd_symbol(manifest, "TradingAnimationGraphics2")?;
    let ball_raw = rom::rom_slice(rom_data, ball_bank, ball_address, 64);
    let frames = image::image_decode_2bpp(&ball_raw, 16, 16, true);
    let ex_ball_names: [&str; 2] = ["cable_ball", "cable_ball_alt"];
    let mut ball_index = 0usize;
    while ball_index < ex_ball_names.len() {
        let mut ball_img = fd_blank(16, 16, 255, 255, 255, 0);
        let mut y = 0usize;
        while y < 8 {
            let mut x = 0usize;
            while x < 8 {
                let from = ((8 + y) * 16 + ball_index * 8 + x) * 4;
                let target_x = [x, 15 - x, x, 15 - x];
                let target_y = [y, y, 15 - y, 15 - y];
                let mut quadrant = 0usize;
                while quadrant < 4 {
                    let to = (target_y[quadrant] * 16 + target_x[quadrant]) * 4;
                    let mut channel = 0usize;
                    while channel < 4 {
                        ball_img[to + channel] = frames[from + channel];
                        channel += 1;
                    }
                    quadrant += 1;
                }
                x += 1;
            }
            y += 1;
        }
        let mut relative = String::from("trade/");
        relative.push_str(ex_ball_names[ball_index]);
        relative.push_str(".png");
        if !fd_save_pixels(save_grant, relative.as_str(), &ball_img, 16, 16) {
            return None;
        }
        ball_index += 1;
    }

    let (bubble_bank, bubble_address) = fd_symbol(manifest, "TradeBubbleIconGFX")?;
    let bubble_raw = rom::rom_slice(rom_data, bubble_bank, bubble_address, 128);
    if !image::image_write_2bpp_transparent(
        save_grant,
        "assets/generated/trade/bubble.png",
        &bubble_raw,
        16,
        32,
    ) {
        return None;
    }

    let mut out = json_build::jb_object_begin();
    json_build::jb_object_add(
        &mut out,
        "gameBoy",
        &json_build::jb_string("assets/generated/trade/game_boy.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "openCable",
        &json_build::jb_string("assets/generated/trade/open_cable.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableHoriz",
        &json_build::jb_string("assets/generated/trade/cable_horiz.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableConn",
        &json_build::jb_string("assets/generated/trade/cable_conn.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableVert",
        &json_build::jb_string("assets/generated/trade/cable_vert.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableCorner",
        &json_build::jb_string("assets/generated/trade/cable_corner.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableEnd",
        &json_build::jb_string("assets/generated/trade/cable_end.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableBall",
        &json_build::jb_string("assets/generated/trade/cable_ball.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "cableBallAlt",
        &json_build::jb_string("assets/generated/trade/cable_ball_alt.png"),
    );
    json_build::jb_object_add(
        &mut out,
        "bubble",
        &json_build::jb_string("assets/generated/trade/bubble.png"),
    );
    let mut source_text = String::from("ROM:TradingAnimationGraphics + ROM:TradeBubbleIconGFX");
    source_text.push_str(" (engine/movie/trade.asm InternalClockTradeAnim)");
    json_build::jb_object_add(&mut out, "source", &json_build::jb_string(source_text.as_str()));
    json_build::jb_object_end(&mut out);
    Some(out)
}

fn fd_extract_yellow_printer_pages(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
) -> Option<String> {
    if fd_symbol(manifest, "DiplomaGraphics").is_none() {
        return None;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "DiplomaGraphics",
        128,
        64,
        "diploma/yellow_tiles.png",
        Some(127 * 16),
        false,
        false,
        false,
    )
    .is_none()
    {
        return None;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "SurfingPikachu2Graphics",
        128,
        48,
        "minigame/hiscore_tiles.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return None;
    }
    if fd_raw_1bpp(
        save_grant,
        manifest,
        rom_data,
        "GFX_ea563",
        8,
        8,
        "printer/hp.png",
        false,
    )
    .is_none()
    {
        return None;
    }
    if fd_raw_1bpp(
        save_grant,
        manifest,
        rom_data,
        "GFX_ea56b",
        8,
        8,
        "printer/lv.png",
        false,
    )
    .is_none()
    {
        return None;
    }

    let ex_byte_members: [(&str, usize); 5] = [
        ("DiplomaPikachuTiles", 10 * 12),
        ("CongratulationsTiles", 11),
        ("DiplomaMewTiles", 4 * 5),
        ("Printer_PrepareSurfingMinigameHighScoreTileMap.Tilemap1", 3 * 8),
        ("Printer_PrepareSurfingMinigameHighScoreTileMap.Tilemap2", 6 * 16),
    ];
    let mut ex_bytes: [Vec<u8>; 5] = [
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    ];
    let mut member_index = 0usize;
    while member_index < ex_byte_members.len() {
        let (bank, address) = match fd_symbol(manifest, ex_byte_members[member_index].0) {
            Some(found) => found,
            None => return None,
        };
        ex_bytes[member_index] =
            rom::rom_slice(rom_data, bank, address, ex_byte_members[member_index].1);
        member_index += 1;
    }

    let mut diploma = json_build::jb_object_begin();
    json_build::jb_object_add(
        &mut diploma,
        "tiles",
        &json_build::jb_string("assets/generated/diploma/yellow_tiles.png"),
    );
    json_build::jb_object_add(
        &mut diploma,
        "pikachu",
        &json_build::jb_array_of_bytes(&ex_bytes[0]),
    );
    json_build::jb_object_add(
        &mut diploma,
        "congrats",
        &json_build::jb_array_of_bytes(&ex_bytes[1]),
    );
    json_build::jb_object_add(&mut diploma, "mew", &json_build::jb_array_of_bytes(&ex_bytes[2]));
    json_build::jb_object_end(&mut diploma);

    let mut hi_score = json_build::jb_object_begin();
    json_build::jb_object_add(
        &mut hi_score,
        "tiles",
        &json_build::jb_string("assets/generated/minigame/hiscore_tiles.png"),
    );
    json_build::jb_object_add(
        &mut hi_score,
        "box1",
        &json_build::jb_array_of_bytes(&ex_bytes[3]),
    );
    json_build::jb_object_add(
        &mut hi_score,
        "box2",
        &json_build::jb_array_of_bytes(&ex_bytes[4]),
    );
    json_build::jb_object_end(&mut hi_score);

    let mut mon_stats = json_build::jb_object_begin();
    json_build::jb_object_add(
        &mut mon_stats,
        "hp",
        &json_build::jb_string("assets/generated/printer/hp.png"),
    );
    json_build::jb_object_add(
        &mut mon_stats,
        "lv",
        &json_build::jb_string("assets/generated/printer/lv.png"),
    );
    json_build::jb_object_end(&mut mon_stats);

    let mut out = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out, "diploma", &diploma);
    json_build::jb_object_add(&mut out, "hiScore", &hi_score);
    json_build::jb_object_add(&mut out, "monStats", &mon_stats);
    json_build::jb_object_end(&mut out);
    Some(out)
}

fn fd_decode_movement_json(
    rom_data: &[u8],
    bank: usize,
    mut address: usize,
    database_bank: usize,
    database_address: usize,
) -> Option<String> {
    let mut out = json_build::jb_array_begin();
    let mut index = 0usize;
    while index < 64 {
        let command = rom::rom_byte(rom_data, bank, address) as usize;
        address += 1;
        if command == 0x3f {
            json_build::jb_array_end(&mut out);
            return Some(out);
        }
        let row = database_address + command * 4;
        let func1 = rom::rom_byte(rom_data, database_bank, row) as usize;
        let mut param1 = rom::rom_byte(rom_data, database_bank, row + 1) as usize;
        if param1 == 0x80 {
            param1 = rom::rom_byte(rom_data, bank, address) as usize;
            address += 1;
        }
        let func2 = rom::rom_byte(rom_data, database_bank, row + 2) as usize;
        let mut param2 = rom::rom_byte(rom_data, database_bank, row + 3) as usize;
        if param2 == 0x80 {
            param2 = rom::rom_byte(rom_data, bank, address) as usize;
            address += 1;
        }
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "cmd", &json_build::jb_number(command));
        json_build::jb_object_add(&mut entry, "func1", &json_build::jb_number(func1));
        json_build::jb_object_add(&mut entry, "param1", &json_build::jb_number(param1));
        json_build::jb_object_add(&mut entry, "func2", &json_build::jb_number(func2));
        json_build::jb_object_add(&mut entry, "param2", &json_build::jb_number(param2));
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut out, &entry);
        index += 1;
    }
    None
}

fn fd_bubble_name(index: usize) -> Option<&'static str> {
    if index == 0 {
        Some("EXCLAMATION_BUBBLE")
    } else if index == 1 {
        Some("QUESTION_BUBBLE")
    } else if index == 2 {
        Some("SMILE_BUBBLE")
    } else if index == 3 {
        Some("SKULL_BUBBLE")
    } else if index == 4 {
        Some("HEART_BUBBLE")
    } else if index == 5 {
        Some("BOLT_BUBBLE")
    } else if index == 6 {
        Some("ZZZ_BUBBLE")
    } else if index == 7 {
        Some("FISH_BUBBLE")
    } else {
        None
    }
}

fn fd_decode_emotion_json(
    rom_data: &[u8],
    bank: usize,
    mut address: usize,
    database_bank: usize,
    database_address: usize,
) -> Option<String> {
    let mut out = json_build::jb_array_begin();
    let mut index = 0usize;
    while index < 64 {
        let op = rom::rom_byte(rom_data, bank, address) as usize;
        address += 1;
        if op == 0xff {
            json_build::jb_array_end(&mut out);
            return Some(out);
        }
        let arg = rom::rom_byte(rom_data, bank, address) as usize;
        let mut entry = json_build::jb_object_begin();
        if op == 1 {
            let pointer = rom::rom_word(rom_data, bank, address);
            address += 2;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("text"));
            json_build::jb_object_add(&mut entry, "pointer", &json_build::jb_number(pointer));
        } else if op == 2 {
            address += 1;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("pcm"));
            if arg != 0xff {
                json_build::jb_object_add(&mut entry, "cry", &json_build::jb_number(arg + 1));
            }
        } else if op == 3 {
            address += 1;
            let bubble = fd_bubble_name(arg)?;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("bubble"));
            json_build::jb_object_add(&mut entry, "bubble", &json_build::jb_string(bubble));
        } else if op == 4 {
            let pointer = rom::rom_word(rom_data, bank, address);
            address += 2;
            let movement =
                fd_decode_movement_json(rom_data, bank, pointer, database_bank, database_address)?;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("move"));
            json_build::jb_object_add(&mut entry, "movement", &movement);
        } else if op == 5 {
            address += 1;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("pikapic"));
            json_build::jb_object_add(&mut entry, "script", &json_build::jb_number(arg));
        } else if op == 6 {
            address += 1;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("subcmd"));
            json_build::jb_object_add(&mut entry, "sub", &json_build::jb_number(arg));
        } else if op == 7 {
            address += 1;
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("delay"));
            json_build::jb_object_add(&mut entry, "frames", &json_build::jb_number(arg));
        } else if op == 9 {
            json_build::jb_object_add(&mut entry, "op", &json_build::jb_string("turnaway"));
        } else if op != 0 && op != 8 && op != 10 {
            return None;
        }
        if op == 0 || op == 8 || op == 10 {
            index += 1;
            continue;
        }
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut out, &entry);
        index += 1;
    }
    None
}

struct ExPikaObject {
    frameset: usize,
    vtile: usize,
    y: usize,
    x: usize,
}

struct ExPikaScript {
    delay: Option<usize>,
    dur: Option<usize>,
    cry: Option<usize>,
    passes: usize,
    thunderbolt: bool,
    gfx: Vec<usize>,
    object_framesets: Vec<usize>,
    object_vtiles: Vec<usize>,
    object_ys: Vec<usize>,
    object_xs: Vec<usize>,
}

fn fd_script_arg(rom_data: &[u8], bank: usize, address: &mut usize) -> usize {
    let found = rom::rom_byte(rom_data, bank, *address) as usize;
    *address += 1;
    found
}

fn fd_finish_script(mut script: ExPikaScript, gfx_len: usize, object_len: usize) -> ExPikaScript {
    script.gfx.truncate(gfx_len);
    script.object_framesets.truncate(object_len);
    script.object_vtiles.truncate(object_len);
    script.object_ys.truncate(object_len);
    script.object_xs.truncate(object_len);
    script
}

fn fd_decode_script(rom_data: &[u8], bank: usize, mut address: usize) -> Option<ExPikaScript> {
    let mut script = ExPikaScript {
        delay: None,
        dur: None,
        cry: None,
        passes: 0,
        thunderbolt: false,
        gfx: Vec::with_capacity(64),
        object_framesets: Vec::with_capacity(64),
        object_vtiles: Vec::with_capacity(64),
        object_ys: Vec::with_capacity(64),
        object_xs: Vec::with_capacity(64),
    };
    script.gfx.resize(64, 0usize);
    script.object_framesets.resize(64, 0usize);
    script.object_vtiles.resize(64, 0usize);
    script.object_ys.resize(64, 0usize);
    script.object_xs.resize(64, 0usize);
    let mut gfx_len = 0usize;
    let mut object_len = 0usize;
    let mut index = 0usize;
    while index < 64 {
        let op = rom::rom_byte(rom_data, bank, address) as usize;
        address += 1;
        if op == 0x01 {
            script.delay = Some(fd_script_arg(rom_data, bank, &mut address));
        } else if op == 0x02 {
            let gfx_id = fd_script_arg(rom_data, bank, &mut address);
            if gfx_len >= 64 {
                return None;
            }
            script.gfx[gfx_len] = gfx_id;
            gfx_len += 1;
        } else if op == 0x03 {
            let frameset = fd_script_arg(rom_data, bank, &mut address);
            let _unused = fd_script_arg(rom_data, bank, &mut address);
            let vtile = fd_script_arg(rom_data, bank, &mut address);
            let x = fd_script_arg(rom_data, bank, &mut address);
            let y = fd_script_arg(rom_data, bank, &mut address);
            if object_len >= 64 {
                return None;
            }
            script.object_framesets[object_len] = frameset;
            script.object_vtiles[object_len] = vtile;
            script.object_ys[object_len] = y;
            script.object_xs[object_len] = x;
            object_len += 1;
        } else if op == 0x06 {
            let _unused = fd_script_arg(rom_data, bank, &mut address);
        } else if op == 0x09 {
            return Some(fd_finish_script(script, gfx_len, object_len));
        } else if op == 0x0a {
            script.dur = Some(rom::rom_word(rom_data, bank, address));
            address += 2;
        } else if op == 0x0b {
            let cry = fd_script_arg(rom_data, bank, &mut address);
            if cry != 0xff && script.cry.is_none() {
                script.cry = Some(cry + 1);
            }
        } else if op == 0x0c {
            script.thunderbolt = true;
        } else if op == 0x0d {
            script.passes += 1;
        } else if op == 0x0e {
            return Some(fd_finish_script(script, gfx_len, object_len));
        }
        index += 1;
    }
    None
}

struct ExPikaFrames {
    tilemaps: Vec<usize>,
    durs: Vec<usize>,
}

fn fd_decode_frameset(
    rom_data: &[u8],
    bank: usize,
    base_address: usize,
    index: usize,
) -> Option<ExPikaFrames> {
    let pointer = rom::rom_word(rom_data, bank, base_address + index * 2);
    let mut frames = ExPikaFrames {
        tilemaps: Vec::with_capacity(64),
        durs: Vec::with_capacity(64),
    };
    frames.tilemaps.resize(64, 0usize);
    frames.durs.resize(64, 0usize);
    let mut frame_index = 0usize;
    while frame_index < 64 {
        let tilemap = rom::rom_byte(rom_data, bank, pointer + frame_index * 2) as usize;
        if tilemap == 0xe0 {
            frames.tilemaps.truncate(frame_index);
            frames.durs.truncate(frame_index);
            return Some(frames);
        }
        let dur = rom::rom_byte(rom_data, bank, pointer + frame_index * 2 + 1) as usize;
        frames.tilemaps[frame_index] = tilemap;
        frames.durs[frame_index] = dur;
        frame_index += 1;
    }
    None
}

struct ExPikaTilemap {
    rows: usize,
    cols: usize,
    cells: Vec<u8>,
}

fn fd_decode_tilemap(
    rom_data: &[u8],
    bank: usize,
    base_address: usize,
    index: usize,
) -> Option<ExPikaTilemap> {
    let pointer = rom::rom_word(rom_data, bank, base_address + index * 2);
    let rows = rom::rom_byte(rom_data, bank, pointer) as usize;
    let cols = rom::rom_byte(rom_data, bank, pointer + 1) as usize;
    let cells = rom::rom_slice(rom_data, bank, pointer + 2, rows * cols);
    Some(ExPikaTilemap {
        rows: rows,
        cols: cols,
        cells: cells,
    })
}

fn fd_load_pikachu_gfx(
    rom_data: &[u8],
    headers_bank: usize,
    headers_address: usize,
    id: usize,
    images: &mut Vec<Vec<u8>>,
    image_widths: &mut Vec<usize>,
    image_count: &mut usize,
) -> Option<(usize, Vec<usize>, Vec<usize>, Vec<usize>)> {
    let row = headers_address + id * 4;
    let size = rom::rom_byte(rom_data, headers_bank, row) as usize;
    let bank = rom::rom_byte(rom_data, headers_bank, row + 1) as usize;
    let address = rom::rom_word(rom_data, headers_bank, row + 2);
    let mut ref_images = Vec::with_capacity(256);
    ref_images.resize(256, 0usize);
    let mut ref_sx = Vec::with_capacity(256);
    ref_sx.resize(256, 0usize);
    let mut ref_sy = Vec::with_capacity(256);
    ref_sy.resize(256, 0usize);
    let mut ref_len = 0usize;
    if size == 0xff {
        if address >= 0x8000 {
            return None;
        }
        let compressed = rom::rom_slice(rom_data, bank, address, 0x8000 - address);
        let (raw, width) = rom::rom_decompress_pic(&compressed)?;
        if width != 5 {
            return None;
        }
        if *image_count >= 256 {
            return None;
        }
        let image_index = *image_count;
        images[image_index] = image::image_decode_2bpp(&raw, width * 8, width * 8, false);
        image_widths[image_index] = width * 8;
        *image_count += 1;
        let mut tile = 0usize;
        while tile < width * width {
            if ref_len >= 256 {
                return None;
            }
            ref_images[ref_len] = image_index;
            ref_sx[ref_len] = (tile / width) * 8;
            ref_sy[ref_len] = (tile % width) * 8;
            ref_len += 1;
            tile += 1;
        }
        ref_images.truncate(ref_len);
        ref_sx.truncate(ref_len);
        ref_sy.truncate(ref_len);
        Some((width * width, ref_images, ref_sx, ref_sy))
    } else {
        let raw = rom::rom_slice(rom_data, bank, address, size * 16);
        if *image_count >= 256 {
            return None;
        }
        let image_index = *image_count;
        images[image_index] = image::image_decode_2bpp(&raw, size * 8, 8, false);
        image_widths[image_index] = size * 8;
        *image_count += 1;
        let mut tile = 0usize;
        while tile < size {
            if ref_len >= 256 {
                return None;
            }
            ref_images[ref_len] = image_index;
            ref_sx[ref_len] = tile * 8;
            ref_sy[ref_len] = 0;
            ref_len += 1;
            tile += 1;
        }
        ref_images.truncate(ref_len);
        ref_sx.truncate(ref_len);
        ref_sy.truncate(ref_len);
        Some((size, ref_images, ref_sx, ref_sy))
    }
}

fn fd_pikachu_paint(
    canvas: &mut [u8],
    canvas_width: usize,
    vram_ids: &[usize],
    vram_sx: &[usize],
    vram_sy: &[usize],
    images: &[Vec<u8>],
    image_widths: &[usize],
    object: &ExPikaObject,
    tilemap: &ExPikaTilemap,
) -> bool {
    let mut row = 0usize;
    while row < tilemap.rows {
        let mut col = 0usize;
        while col < tilemap.cols {
            let cell = tilemap.cells[row * tilemap.cols + col] as usize;
            let y = object.y + row;
            let x = object.x + col;
            if cell != 0xff && y < 5 && x < 5 {
                let vram_id = (cell + object.vtile) % 0x100;
                let image_index = vram_ids[vram_id];
                if image_index == usize::MAX || image_index >= images.len() {
                    return false;
                }
                fd_blit(
                    canvas,
                    canvas_width,
                    &images[image_index],
                    image_widths[image_index],
                    x * 8,
                    y * 8,
                    vram_sx[vram_id],
                    vram_sy[vram_id],
                    8,
                    8,
                    false,
                );
            }
            col += 1;
        }
        row += 1;
    }
    true
}

fn fd_pikachu_compose(
    vram_ids: &[usize],
    vram_sx: &[usize],
    vram_sy: &[usize],
    images: &[Vec<u8>],
    image_widths: &[usize],
    base_object: &ExPikaObject,
    base_map: &ExPikaTilemap,
    overlay_object: &ExPikaObject,
    overlay_map: Option<&ExPikaTilemap>,
) -> Option<Vec<u8>> {
    let mut canvas = fd_blank(40, 40, 255, 255, 255, 255);
    if !fd_pikachu_paint(
        &mut canvas,
        40,
        vram_ids,
        vram_sx,
        vram_sy,
        images,
        image_widths,
        base_object,
        base_map,
    ) {
        return None;
    }
    if let Some(found) = overlay_map {
        if !fd_pikachu_paint(
            &mut canvas,
            40,
            vram_ids,
            vram_sx,
            vram_sy,
            images,
            image_widths,
            overlay_object,
            found,
        ) {
            return None;
        }
    }
    image::image_matte_color0(&mut canvas, 40, 40);
    Some(canvas)
}

fn fd_extract_pikachu_pics(
    save_grant: u64,
    manifest: &[u8],
    rom_data: &[u8],
) -> Option<String> {
    let ex_required: [&str; 12] = [
        "PikachuEmotionTable",
        "PikachuMovementDatabase",
        "SineWave_3f",
        "PikaPicAnimPointers",
        "PikaPicAnimBGFramesPointers",
        "PikaPicTilemapPointers",
        "PikaPicAnimGFXHeaders",
        "PikachuMoodLookupTable",
        "PikaPicAnimationScriptPointerLookupTable",
        "MapSpecificPikachuExpression.Emotions",
        "IsPlayerPikachuAsleepInParty",
        "PikaPicAnimThunderboltPals",
    ];
    let mut ex_locations: [(usize, usize); 12] = [(0, 0); 12];
    let mut name_index = 0usize;
    while name_index < ex_required.len() {
        match fd_symbol(manifest, ex_required[name_index]) {
            Some(found) => ex_locations[name_index] = found,
            None => return None,
        }
        name_index += 1;
    }
    let emotion_bank = ex_locations[0].0;
    let emotion_address = ex_locations[0].1;
    let database_bank = ex_locations[1].0;
    let database_address = ex_locations[1].1;
    let sine_bank = ex_locations[2].0;
    let sine_address = ex_locations[2].1;
    let pic_bank = ex_locations[3].0;
    let pic_address = ex_locations[3].1;
    let frameset_bank = ex_locations[4].0;
    let frameset_address = ex_locations[4].1;
    let tilemap_bank = ex_locations[5].0;
    let tilemap_address = ex_locations[5].1;
    let headers_bank = ex_locations[6].0;
    let headers_address = ex_locations[6].1;
    let mood_bank = ex_locations[7].0;
    let mood_address = ex_locations[7].1;
    let matrix_bank = ex_locations[8].0;
    let matrix_address = ex_locations[8].1;
    let modifier_bank = ex_locations[9].0;
    let modifier_address = ex_locations[9].1;
    let modifier_end = ex_locations[10].1;
    let pals_bank = ex_locations[11].0;
    let pals_address = ex_locations[11].1;

    let mut emotions = json_build::jb_object_begin();
    let mut emotion_index = 0usize;
    while emotion_index < 33 {
        let pointer = rom::rom_word(rom_data, emotion_bank, emotion_address + emotion_index * 2);
        let encoded = fd_decode_emotion_json(
            rom_data,
            emotion_bank,
            pointer,
            database_bank,
            database_address,
        )?;
        json_build::jb_object_add_index(
            &mut emotions,
            emotion_index,
            &encoded,
        );
        emotion_index += 1;
    }
    json_build::jb_object_end(&mut emotions);

    let mut sine = json_build::jb_object_begin();
    let mut sine_index = 0usize;
    while sine_index < 32 {
        let word = rom::rom_word(rom_data, sine_bank, sine_address + sine_index * 2);
        json_build::jb_object_add_index(&mut sine, sine_index + 1, &json_build::jb_number(word));
        sine_index += 1;
    }
    json_build::jb_object_end(&mut sine);

    let mut mood_columns = json_build::jb_array_begin();
    let mut columns = 0usize;
    let mut mood_index = 0usize;
    while mood_index < 16 {
        let limit = rom::rom_byte(rom_data, mood_bank, mood_address + mood_index * 2) as usize;
        let column = rom::rom_byte(rom_data, mood_bank, mood_address + mood_index * 2 + 1) as usize;
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "limit", &json_build::jb_number(limit));
        json_build::jb_object_add(&mut entry, "column", &json_build::jb_number(column));
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut mood_columns, &entry);
        if column > columns {
            columns = column;
        }
        mood_index += 1;
        if limit == 0xff {
            break;
        }
    }
    json_build::jb_array_end(&mut mood_columns);

    let mut mood_rows = json_build::jb_array_begin();
    let mut row_index = 0usize;
    while row_index < 16 {
        let row = matrix_address + row_index * (columns + 1);
        let limit = rom::rom_byte(rom_data, matrix_bank, row) as usize;
        let mut entry = json_build::jb_object_begin();
        let mut column = 1usize;
        while column <= columns {
            let cell = rom::rom_byte(rom_data, matrix_bank, row + column) as usize;
            json_build::jb_object_add_index(
                &mut entry,
                column,
                &json_build::jb_number(cell),
            );
            column += 1;
        }
        json_build::jb_object_add(&mut entry, "limit", &json_build::jb_number(limit));
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut mood_rows, &entry);
        row_index += 1;
        if limit == 0xff {
            break;
        }
    }
    json_build::jb_array_end(&mut mood_rows);

    if modifier_end < modifier_address {
        return None;
    }
    let modifiers = rom::rom_slice(
        rom_data,
        modifier_bank,
        modifier_address,
        modifier_end - modifier_address,
    );

    let mut pals = json_build::jb_array_begin();
    let mut pal_index = 0usize;
    while pal_index < 64 {
        let frames = rom::rom_byte(rom_data, pals_bank, pals_address + pal_index * 2) as usize;
        if frames == 0xff {
            break;
        }
        let bgp = rom::rom_byte(rom_data, pals_bank, pals_address + pal_index * 2 + 1) as usize;
        let mut entry = json_build::jb_object_begin();
        json_build::jb_object_add(&mut entry, "frames", &json_build::jb_number(frames));
        json_build::jb_object_add(&mut entry, "bgp", &json_build::jb_number(bgp));
        json_build::jb_object_end(&mut entry);
        json_build::jb_array_add(&mut pals, &entry);
        pal_index += 1;
    }
    json_build::jb_array_end(&mut pals);

    let mut pictures = json_build::jb_object_begin();
    let mut first_picture = String::new();
    let mut id = 1usize;
    while id < 0x1d {
        let pointer = rom::rom_word(rom_data, pic_bank, pic_address + id * 2);
        let script = fd_decode_script(rom_data, pic_bank, pointer)?;
        let mut images: Vec<Vec<u8>> = Vec::with_capacity(256);
        images.resize(256, Vec::new());
        let mut image_widths: Vec<usize> = Vec::with_capacity(256);
        image_widths.resize(256, 0usize);
        let mut image_count = 0usize;
        let mut vram_ids = Vec::with_capacity(0x100);
        vram_ids.resize(0x100, usize::MAX);
        let mut vram_sx = Vec::with_capacity(0x100);
        vram_sx.resize(0x100, 0);
        let mut vram_sy = Vec::with_capacity(0x100);
        vram_sy.resize(0x100, 0);
        let mut next_tile = 0x80;
        let mut gfx_index = 0usize;
        while gfx_index < script.gfx.len() {
            let (size, ref_images, ref_sx, ref_sy) = fd_load_pikachu_gfx(
                rom_data,
                headers_bank,
                headers_address,
                script.gfx[gfx_index],
                &mut images,
                &mut image_widths,
                &mut image_count,
            )?;
            let mut tile = 0usize;
            while tile < ref_images.len() {
                let vram_id = next_tile + tile;
                if vram_id >= 0x100 || tile >= size {
                    return None;
                }
                vram_ids[vram_id] = ref_images[tile];
                vram_sx[vram_id] = ref_sx[tile];
                vram_sy[vram_id] = ref_sy[tile];
                tile += 1;
            }
            next_tile += size;
            gfx_index += 1;
        }
        if script.object_framesets.len() != 2 {
            return None;
        }
        let base_object = ExPikaObject {
            frameset: script.object_framesets[0],
            vtile: script.object_vtiles[0],
            y: script.object_ys[0],
            x: script.object_xs[0],
        };
        let overlay_object = ExPikaObject {
            frameset: script.object_framesets[1],
            vtile: script.object_vtiles[1],
            y: script.object_ys[1],
            x: script.object_xs[1],
        };
        if overlay_object.frameset >= 0x23 {
            return None;
        }
        let base_frames = fd_decode_frameset(
            rom_data,
            frameset_bank,
            frameset_address,
            base_object.frameset,
        )?;
        if base_frames.tilemaps.len() != 1 || base_frames.durs.len() != 1 {
            return None;
        }
        if base_frames.durs[0] != 0 {
            return None;
        }
        let base_map = fd_decode_tilemap(
            rom_data,
            tilemap_bank,
            tilemap_address,
            base_frames.tilemaps[0],
        )?;
        let base_pixels = fd_pikachu_compose(
            &vram_ids,
            &vram_sx,
            &vram_sy,
            &images[..image_count],
            &image_widths[..image_count],
            &base_object,
            &base_map,
            &overlay_object,
            None,
        )?;
        let mut base_relative = String::from("pikachu/pikapic_");
        base_relative.push_str(&json_build::jb_number(id));
        base_relative.push_str(".png");
        if !fd_save_pixels(save_grant, base_relative.as_str(), &base_pixels, 40, 40) {
            return None;
        }

        let mut pic = json_build::jb_object_begin();
        if let Some(found) = script.dur {
            json_build::jb_object_add(&mut pic, "dur", &json_build::jb_number(found));
        }
        if let Some(found) = script.cry {
            json_build::jb_object_add(&mut pic, "cry", &json_build::jb_number(found));
        }
        json_build::jb_object_add(&mut pic, "passes", &json_build::jb_number(script.passes));
        let mut image_path = String::from("assets/generated/pikachu/pikapic_");
        image_path.push_str(&json_build::jb_number(id));
        image_path.push_str(".png");
        json_build::jb_object_add(&mut pic, "image", &json_build::jb_string(image_path.as_str()));
        if script.thunderbolt {
            let delay = match script.delay {
                Some(found) => found,
                None => 0,
            };
            json_build::jb_object_add(&mut pic, "boltDelay", &json_build::jb_number(delay));
        }
        let overlay_frames =
            fd_decode_frameset(rom_data, frameset_bank, frameset_address, overlay_object.frameset)?;
        let mut frames = json_build::jb_array_begin();
        let mut written: Vec<String> = Vec::with_capacity(256);
        written.resize(256, String::new());
        let mut written_len = 0usize;
        let mut frame_index = 0usize;
        while frame_index < overlay_frames.tilemaps.len() {
            let tilemap_value = overlay_frames.tilemaps[frame_index];
            let dur_value = overlay_frames.durs[frame_index];
            let mut frame_json = json_build::jb_object_begin();
            json_build::jb_object_add(
                &mut frame_json,
                "tilemap",
                &json_build::jb_number(tilemap_value),
            );
            json_build::jb_object_add(
                &mut frame_json,
                "dur",
                &json_build::jb_number(dur_value),
            );
            if tilemap_value != 0 {
                let mut overlay_name = String::from("pikapic_");
                overlay_name.push_str(&json_build::jb_number(id));
                overlay_name.push('_');
                overlay_name.push_str(&json_build::jb_number(tilemap_value));
                overlay_name.push_str(".png");
                let mut already = false;
                let mut written_index = 0usize;
                while written_index < written_len {
                    if written[written_index] == overlay_name {
                        already = true;
                        break;
                    }
                    written_index += 1;
                }
                if !already {
                    let overlay_map = fd_decode_tilemap(
                        rom_data,
                        tilemap_bank,
                        tilemap_address,
                        tilemap_value,
                    )?;
                    let overlay_pixels = fd_pikachu_compose(
                        &vram_ids,
                        &vram_sx,
                        &vram_sy,
                        &images[..image_count],
                        &image_widths[..image_count],
                        &base_object,
                        &base_map,
                        &overlay_object,
                        Some(&overlay_map),
                    )?;
                    let mut overlay_relative = String::from("pikachu/");
                    overlay_relative.push_str(overlay_name.as_str());
                    if !fd_save_pixels(
                        save_grant,
                        overlay_relative.as_str(),
                        &overlay_pixels,
                        40,
                        40,
                    ) {
                        return None;
                    }
                    if written_len >= 256 {
                        return None;
                    }
                    written[written_len] = overlay_name.clone();
                    written_len += 1;
                }
                let mut frame_image = String::from("assets/generated/pikachu/");
                frame_image.push_str(overlay_name.as_str());
                json_build::jb_object_add(
                    &mut frame_json,
                    "image",
                    &json_build::jb_string(frame_image.as_str()),
                );
            }
            json_build::jb_object_end(&mut frame_json);
            json_build::jb_array_add(&mut frames, &frame_json);
            frame_index += 1;
        }
        json_build::jb_object_end(&mut frames);
        json_build::jb_object_add(&mut pic, "frames", &frames);
        json_build::jb_object_end(&mut pic);
        if id == 1 {
            first_picture = pic.clone();
        }
        json_build::jb_object_add_index(&mut pictures, id, &pic);
        id += 1;
    }
    json_build::jb_object_add_index(&mut pictures, 0, &first_picture);
    json_build::jb_object_end(&mut pictures);

    let mut out = json_build::jb_object_begin();
    json_build::jb_object_add(&mut out, "emotions", &emotions);
    json_build::jb_object_add(&mut out, "sine", &sine);
    json_build::jb_object_add(&mut out, "moodColumns", &mood_columns);
    json_build::jb_object_add(&mut out, "moodRows", &mood_rows);
    json_build::jb_object_add(
        &mut out,
        "modifierEmotions",
        &json_build::jb_array_of_bytes(&modifiers),
    );
    json_build::jb_object_add(&mut out, "thunderboltPals", &pals);
    json_build::jb_object_add(&mut out, "pics", &pictures);
    json_build::jb_object_end(&mut out);
    Some(out)
}

fn fd_blank_png(save_grant: u64, relative: &str, width: usize, height: usize, r: u8, g: u8, b: u8, a: u8) -> bool {
    let pixels = fd_blank(width, height, r, g, b, a);
    fd_save_pixels(save_grant, relative, &pixels, width, height)
}

fn fd_build_slot_symbols(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let field = match fd_member_field(manifest, "field") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let slots = match fd_member_field(field, "slotSymbols") {
        Some(found) => &field[found.0..found.1],
        None => return false,
    };
    let order_slice = match fd_member_field(slots, "order") {
        Some(found) => &slots[found.0..found.1],
        None => return false,
    };
    let symbols_slice = match fd_member_field(slots, "symbols") {
        Some(found) => &slots[found.0..found.1],
        None => return false,
    };
    let order = fd_array_strings(order_slice);

    let slot_sheet = match fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "SlotMachineTiles2",
        32,
        48,
        "slots/red_slots_2.png",
        None,
        false,
        false,
        false,
    ) {
        Some(found) => found,
        None => return false,
    };
    let mut transparent_slots = fd_blank(32, 48, 255, 255, 255, 0);
    let mut y = 0usize;
    while y < 48 {
        let mut x = 0usize;
        while x < 32 {
            let from = (y * 32 + x) * 4;
            let to = from;
            transparent_slots[to] = slot_sheet[from];
            transparent_slots[to + 1] = slot_sheet[from + 1];
            transparent_slots[to + 2] = slot_sheet[from + 2];
            if slot_sheet[from] == 255
                && slot_sheet[from + 1] == 255
                && slot_sheet[from + 2] == 255
                && slot_sheet[from + 3] == 255
            {
                transparent_slots[to + 3] = 0;
            } else {
                transparent_slots[to + 3] = slot_sheet[from + 3];
            }
            x += 1;
        }
        y += 1;
    }

    let mut sheet = fd_blank(order.len() * 16, 16, 255, 255, 255, 0);
    let mut name_index = 0usize;
    while name_index < order.len() {
        let name = order[name_index].as_str();
        let entry = match fd_member_field(symbols_slice, name) {
            Some(found) => &symbols_slice[found.0..found.1],
            None => return false,
        };
        let tiles_value = match fd_number_member(entry, "tiles") {
            Some(found) => found,
            None => return false,
        };
        let high = tiles_value / 0x100;
        let low = tiles_value % 0x100;
        let ex_rows: [usize; 2] = [high, low];
        let mut row_index = 0usize;
        while row_index < 2 {
            let tile_id = ex_rows[row_index];
            let source_x = (tile_id % 4) * 8;
            let source_y = (tile_id / 4) * 8;
            fd_blit(
                &mut sheet,
                order.len() * 16,
                &transparent_slots,
                32,
                name_index * 16,
                row_index * 8,
                source_x,
                source_y,
                16,
                8,
                false,
            );
            row_index += 1;
        }
        name_index += 1;
    }
    fd_save_pixels(save_grant, "slots/symbols.png", &sheet, order.len() * 16, 16)
}

fn fd_emote_label(name: &str) -> Option<&'static str> {
    if name == "EXCLAMATION_BUBBLE" {
        Some("ShockEmote")
    } else if name == "QUESTION_BUBBLE" {
        Some("QuestionEmote")
    } else if name == "SMILE_BUBBLE" {
        Some("HappyEmote")
    } else if name == "SKULL_BUBBLE" {
        Some("SkullEmote")
    } else if name == "HEART_BUBBLE" {
        Some("HeartEmote")
    } else if name == "BOLT_BUBBLE" {
        Some("BoltEmote")
    } else if name == "ZZZ_BUBBLE" {
        Some("ZzzEmote")
    } else if name == "FISH_BUBBLE" {
        Some("FishEmote")
    } else {
        None
    }
}

fn fd_extract_emotes(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let field = match fd_member_field(manifest, "field") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let mut labels: Vec<String> = Vec::with_capacity(4096);
    labels.resize(4096, String::new());
    let mut labels_len = 0usize;
    if let Some(bubbles_section) = fd_member_field(field, "emotionBubbles") {
        let bubbles_object = &field[bubbles_section.0..bubbles_section.1];
        if let Some(bubbles_range) = fd_member_field(bubbles_object, "bubbles") {
            let bubbles = &bubbles_object[bubbles_range.0..bubbles_range.1];
            let count = json::jq_array_count(bubbles);
            let mut index = 0usize;
            while index < count {
                let item = match json::jq_array_item(bubbles, index) {
                    Some(found) => found,
                    None => return false,
                };
                let name = match fd_string_member(&bubbles[item.0..item.1], "name") {
                    Some(found) => found,
                    None => return false,
                };
                if labels_len >= 4096 {
                    return false;
                }
                match fd_emote_label(name.as_str()) {
                    Some(label) => {
                        labels[labels_len] = String::from(label);
                        labels_len += 1;
                    }
                    None => return false,
                }
                index += 1;
            }
        }
    }
    if labels_len == 0 {
        labels[0] = String::from("ShockEmote");
        labels[1] = String::from("QuestionEmote");
        labels[2] = String::from("HappyEmote");
        labels_len = 3;
    }
    let mut emotes = fd_blank(labels_len * 16, 16, 255, 255, 255, 0);
    let mut index = 0usize;
    while index < labels_len {
        let (bank, address) = match fd_symbol(manifest, labels[index].as_str()) {
            Some(found) => found,
            None => return false,
        };
        let raw = rom::rom_slice(rom_data, bank, address, 64);
        let image_pixels = image::image_decode_2bpp(&raw, 16, 16, true);
        fd_blit(
            &mut emotes,
            labels_len * 16,
            &image_pixels,
            16,
            index * 16,
            0,
            0,
            0,
            16,
            16,
            false,
        );
        index += 1;
    }
    fd_save_pixels(save_grant, "emotes.png", &emotes, labels_len * 16, 16)
}

fn fd_extract_cut_tree(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let constants = match fd_member_field(manifest, "constants") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    let order_slice = match fd_member_field(constants, "tilesetOrder") {
        Some(found) => &constants[found.0..found.1],
        None => return false,
    };
    let order = fd_array_strings(order_slice);
    let mut overworld_index = 0usize;
    let mut found_index = false;
    let mut index = 0usize;
    while index < order.len() {
        if order[index] == "OVERWORLD" {
            overworld_index = index + 1;
            found_index = true;
            break;
        }
        index += 1;
    }
    if !found_index {
        return false;
    }
    let (header_bank, header_address) = match fd_symbol(manifest, "Tilesets") {
        Some(found) => found,
        None => return false,
    };
    let row_address = header_address + (overworld_index - 1) * 12;
    let gfx_bank = rom::rom_byte(rom_data, header_bank, row_address) as usize;
    let gfx_pointer = rom::rom_word(rom_data, header_bank, row_address + 3);
    let mut cut_tree = fd_blank(16, 16, 255, 255, 255, 0);
    let ex_specs: [(usize, usize, usize); 4] = [
        (0x2d, 0, 0),
        (0x2e, 8, 0),
        (0x3d, 0, 8),
        (0x3e, 8, 8),
    ];
    let mut spec_index = 0usize;
    while spec_index < ex_specs.len() {
        let spec = ex_specs[spec_index];
        let raw = rom::rom_slice(rom_data, gfx_bank, gfx_pointer + spec.0 * 16, 16);
        let tile_pixels = image::image_decode_2bpp(&raw, 8, 8, true);
        fd_blit(
            &mut cut_tree,
            16,
            &tile_pixels,
            8,
            spec.1,
            spec.2,
            0,
            0,
            8,
            8,
            false,
        );
        spec_index += 1;
    }
    fd_save_pixels(save_grant, "fx/cut_tree.png", &cut_tree, 16, 16)
}

fn fd_build_trash_json(manifest: &[u8], rom_data: &[u8], trash: &[u8]) -> Option<String> {
    let adjacent = match fd_member_field(trash, "adjacent") {
        Some(found) => &trash[found.0..found.1],
        None => return None,
    };
    let keys = json::jq_object_keys(adjacent);
    let mut converted = json_build::jb_object_begin();
    let mut index = 0usize;
    while index < keys.len() {
        let key_index = match fd_parse_usize_string(keys[index].as_str()) {
            Some(found) => found,
            None => return None,
        };
        let raw = match fd_member_field(adjacent, keys[index].as_str()) {
            Some(found) => &adjacent[found.0..found.1],
            None => return None,
        };
        fd_object_add_index_raw(&mut converted, key_index, raw);
        index += 1;
    }
    json_build::jb_object_end(&mut converted);

    let mut overrides = [
        fd_json_override("adjacent", converted),
        fd_json_remove(""),
    ];
    let mut override_count = 1usize;
    if let Some((bank, address)) = fd_symbol(manifest, "GymTrashCans3c") {
        let bytes = rom::rom_slice(rom_data, bank, address, 0x280);
        overrides[1] = fd_json_override(
            "yellowTable",
            json_build::jb_array_of_bytes(&bytes),
        );
        override_count = 2;
    }
    Some(fd_patch_object(trash, &overrides[..override_count]))
}

pub(crate) fn ex_extract_field(save_grant: u64, manifest: &[u8], rom_data: &[u8]) -> bool {
    let field = match fd_member_field(manifest, "field") {
        Some(found) => &manifest[found.0..found.1],
        None => return false,
    };
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "PokemonLogoGraphics",
        128,
        56,
        "title/pokemon_logo.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_1bpp(
        save_grant,
        manifest,
        rom_data,
        "Version_GFX",
        80,
        8,
        "title/red_version.png",
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "PlayerCharacterTitleGraphics",
        40,
        56,
        "title/player.png",
        None,
        false,
        true,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "NintendoCopyrightLogoGraphics",
        152,
        8,
        "title/copyright.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "GameFreakLogoGraphics",
        72,
        8,
        "title/gamefreak_inc.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }

    if let Some((gf_bank, gf_address)) = fd_symbol(manifest, "GameFreakLogoGraphics") {
        if let Some((tb_bank, tb_address)) = fd_symbol(manifest, "TextBoxGraphics") {
            if tb_bank == gf_bank && tb_address == gf_address + 9 * 16 + 16 {
                let raw = rom::rom_slice(rom_data, gf_bank, gf_address + 9 * 16, 16);
                if !fd_save_raw_2bpp(save_grant, "title/nine.png", &raw, 8, 8) {
                    return false;
                }
            }
        }
    }

    if !fd_extract_yellow_title_art(save_grant, manifest, rom_data) {
        return false;
    }

    let falling_star = match fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "FallingStar",
        8,
        8,
        "intro/falling_star.png",
        None,
        false,
        true,
        false,
    ) {
        Some(found) => found,
        None => return false,
    };
    let mut blink = fd_blank(8, 8, 255, 255, 255, 0);
    let mut blink_index = 0usize;
    while blink_index < 8 * 8 {
        let from = blink_index * 4;
        if falling_star[from + 3] != 0 && falling_star[from] == 170 {
            let mut channel = 0usize;
            while channel < 4 {
                blink[from + channel] = falling_star[from + channel];
                channel += 1;
            }
        }
        blink_index += 1;
    }
    if !fd_save_pixels(save_grant, "intro/falling_star_blink.png", &blink, 8, 8) {
        return false;
    }

    let (game_freak_bank, game_freak_address) = match fd_symbol(manifest, "GameFreakIntro") {
        Some(found) => found,
        None => return false,
    };
    let presents_length = 104 * 8 / 4;
    let presents_raw = rom::rom_slice(
        rom_data,
        game_freak_bank,
        game_freak_address,
        presents_length,
    );
    let presents = image::image_decode_2bpp(&presents_raw, 104, 8, true);
    if !fd_save_pixels(save_grant, "intro/gamefreak_presents.png", &presents, 104, 8) {
        return false;
    }
    let logo_raw = rom::rom_slice(
        rom_data,
        game_freak_bank,
        game_freak_address + presents_length,
        16 * 24 / 4,
    );
    let intro_logo = image::image_decode_2bpp(&logo_raw, 16, 24, true);
    if !fd_save_pixels(save_grant, "intro/gamefreak_logo.png", &intro_logo, 16, 24) {
        return false;
    }

    let mut text_image = fd_blank(80, 8, 255, 255, 255, 0);
    let ex_text_tiles: [Option<usize>; 10] = [
        Some(0), Some(1), Some(2), Some(3), None, Some(4), Some(5), Some(3), Some(1), Some(6),
    ];
    let mut tile_index = 0usize;
    while tile_index < ex_text_tiles.len() {
        if let Some(tile_id) = ex_text_tiles[tile_index] {
            fd_blit(
                &mut text_image,
                80,
                &presents,
                104,
                tile_index * 8,
                0,
                tile_id * 8,
                0,
                8,
                8,
                false,
            );
        }
        tile_index += 1;
    }
    if !fd_save_pixels(save_grant, "intro/gamefreak_text.png", &text_image, 80, 8) {
        return false;
    }

    let (move_bank, move_address) = match fd_symbol(manifest, "MoveAnimationTiles1") {
        Some(found) => found,
        None => return false,
    };
    let mut star = fd_blank(16, 16, 255, 255, 255, 0);
    let ex_star_specs: [(usize, usize); 2] = [(0, 3), (1, 19)];
    let mut star_index = 0usize;
    while star_index < ex_star_specs.len() {
        let spec = ex_star_specs[star_index];
        let raw = rom::rom_slice(rom_data, move_bank, move_address + spec.1 * 16, 16);
        let tile_pixels = image::image_decode_2bpp(&raw, 8, 8, true);
        fd_blit(&mut star, 16, &tile_pixels, 8, 0, spec.0 * 8, 0, 0, 8, 8, false);
        fd_blit(&mut star, 16, &tile_pixels, 8, 8, spec.0 * 8, 0, 0, 8, 8, true);
        star_index += 1;
    }
    if !fd_save_pixels(save_grant, "intro/big_star.png", &star, 16, 16) {
        return false;
    }

    if fd_symbol(manifest, "FightIntroBackMon").is_some() {
        let (gengar_bank, gengar_address) = match fd_symbol(manifest, "FightIntroBackMon") {
            Some(found) => found,
            None => return false,
        };
        let gengar_raw = rom::rom_slice(rom_data, gengar_bank, gengar_address, 96 * 16);
        let mut gengar_tiles: Vec<Vec<u8>> = Vec::with_capacity(96);
        gengar_tiles.resize(96, Vec::new());
        let mut tile = 0usize;
        while tile < 96 {
            let one = &gengar_raw[tile * 16..tile * 16 + 16];
            gengar_tiles[tile] = image::image_decode_2bpp(one, 8, 8, false);
            tile += 1;
        }
        let mut pose_number = 1usize;
        while pose_number <= 3 {
            let mut label = String::from("GengarIntroTiles");
            label.push_str(&json_build::jb_number(pose_number));
            let (map_bank, map_address) = match fd_symbol(manifest, label.as_str()) {
                Some(found) => found,
                None => return false,
            };
            let ids = rom::rom_slice(rom_data, map_bank, map_address, 49);
            let mut pose = fd_blank(56, 56, 0, 0, 0, 0);
            let mut index = 0usize;
            while index < ids.len() {
                let tile_id = ids[index] as usize;
                if tile_id >= gengar_tiles.len() {
                    return false;
                }
                fd_blit(
                    &mut pose,
                    56,
                    &gengar_tiles[tile_id],
                    8,
                    (index % 7) * 8,
                    (index / 7) * 8,
                    0,
                    0,
                    8,
                    8,
                    false,
                );
                index += 1;
            }
            image::image_matte_color0(&mut pose, 56, 56);
            let mut relative = String::from("intro/gengar_");
            relative.push_str(&json_build::jb_number(pose_number));
            relative.push_str(".png");
            if !fd_save_pixels(save_grant, relative.as_str(), &pose, 56, 56) {
                return false;
            }
            pose_number += 1;
        }
    } else {
        let mut pose_number = 1usize;
        while pose_number <= 3 {
            let mut relative = String::from("intro/gengar_");
            relative.push_str(&json_build::jb_number(pose_number));
            relative.push_str(".png");
            if !fd_blank_png(save_grant, relative.as_str(), 56, 56, 0, 0, 0, 0) {
                return false;
            }
            pose_number += 1;
        }
    }

    if fd_symbol(manifest, "FightIntroFrontMon").is_some() {
        let ex_labels: [&str; 3] = [
            "FightIntroFrontMon",
            "FightIntroFrontMon2",
            "FightIntroFrontMon3",
        ];
        let mut pose_number = 1usize;
        while pose_number <= 3 {
            let mut relative = String::from("intro/red_nidorino_");
            relative.push_str(&json_build::jb_number(pose_number));
            relative.push_str(".png");
            if fd_raw_2bpp(
                save_grant,
                manifest,
                rom_data,
                ex_labels[pose_number - 1],
                48,
                48,
                relative.as_str(),
                None,
                true,
                true,
                false,
            )
            .is_none()
            {
                return false;
            }
            pose_number += 1;
        }
    } else {
        let mut pose_number = 1usize;
        while pose_number <= 3 {
            let mut relative = String::from("intro/red_nidorino_");
            relative.push_str(&json_build::jb_number(pose_number));
            relative.push_str(".png");
            if !fd_blank_png(save_grant, relative.as_str(), 48, 48, 255, 255, 255, 0) {
                return false;
            }
            pose_number += 1;
        }
    }

    if fd_symbol(manifest, "YellowIntroGraphics1").is_some() {
        if fd_raw_2bpp(
            save_grant,
            manifest,
            rom_data,
            "YellowIntroGraphics1",
            128,
            64,
            "intro/yellow_intro_1.png",
            None,
            false,
            false,
            false,
        )
        .is_none()
        {
            return false;
        }
    }
    if fd_symbol(manifest, "YellowIntroGraphics2").is_some() {
        if fd_raw_2bpp(
            save_grant,
            manifest,
            rom_data,
            "YellowIntroGraphics2",
            128,
            128,
            "intro/yellow_intro_2.png",
            None,
            false,
            true,
            false,
        )
        .is_none()
        {
            return false;
        }
    }
    if fd_symbol(manifest, "YellowIntroCloudGFX").is_some() {
        if fd_raw_2bpp(
            save_grant,
            manifest,
            rom_data,
            "YellowIntroCloudGFX",
            32,
            16,
            "intro/clouds.png",
            None,
            false,
            false,
            false,
        )
        .is_none()
        {
            return false;
        }
    }

    let mut shrink_number = 1usize;
    while shrink_number <= 2 {
        let mut label = String::from("ShrinkPic");
        label.push_str(&json_build::jb_number(shrink_number));
        let mut relative = String::from("intro/shrink");
        relative.push_str(&json_build::jb_number(shrink_number));
        relative.push_str(".png");
        if fd_write_compressed_pic(save_grant, manifest, rom_data, label.as_str(), relative.as_str())
            .is_none()
        {
            return false;
        }
        shrink_number += 1;
    }

    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "SlotMachineTiles1",
        128,
        24,
        "slots/red_slots_1.png",
        Some(0x250),
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }
    if !fd_build_slot_symbols(save_grant, manifest, rom_data) {
        return false;
    }
    if !fd_extract_emotes(save_grant, manifest, rom_data) {
        return false;
    }

    let trade_art = match fd_extract_trade_art(save_grant, manifest, rom_data) {
        Some(found) => found,
        None => return false,
    };

    let ex_surf_specs: [(&str, usize, usize, bool, &str); 3] = [
        ("SurfingPikachu1Graphics1", 65, 40, false, "minigame/surf_1a.png"),
        ("SurfingPikachu1Graphics2", 256, 128, true, "minigame/surf_1b.png"),
        ("SurfingPikachu1Graphics3", 144, 96, true, "minigame/surf_1c.png"),
    ];
    let mut surf_index = 0usize;
    while surf_index < ex_surf_specs.len() {
        let spec = ex_surf_specs[surf_index];
        if fd_symbol(manifest, spec.0).is_some() {
            let (bank, address) = match fd_symbol(manifest, spec.0) {
                Some(found) => found,
                None => return false,
            };
            let tiles_per_row = spec.2 / 8;
            if tiles_per_row == 0 || spec.1 % tiles_per_row != 0 {
                return false;
            }
            let sheet_height = spec.1 / tiles_per_row * 8;
            let raw = rom::rom_slice(rom_data, bank, address, spec.1 * 16);
            let pixels = image::image_decode_2bpp(&raw, spec.2, sheet_height, spec.3);
            if !fd_save_pixels(save_grant, spec.4, &pixels, spec.2, sheet_height) {
                return false;
            }
        }
        surf_index += 1;
    }
    if !fd_extract_surfing_title_art(save_grant, manifest, rom_data) {
        return false;
    }
    let yellow_pages = if fd_symbol(manifest, "DiplomaGraphics").is_some() {
        match fd_extract_yellow_printer_pages(save_grant, manifest, rom_data) {
            Some(found) => Some(found),
            None => return false,
        }
    } else {
        None
    };

    let pikachu_pics = if fd_symbol(manifest, "PikaPicAnimPointers").is_some() {
        match fd_extract_pikachu_pics(save_grant, manifest, rom_data) {
            Some(found) => Some(found),
            None => return false,
        }
    } else {
        None
    };

    if fd_raw_1bpp(
        save_grant,
        manifest,
        rom_data,
        "LedgeHoppingShadow",
        8,
        8,
        "fx/shadow.png",
        true,
    )
    .is_none()
    {
        return false;
    }
    let ex_fx: [(&str, usize, usize, &str); 6] = [
        ("RedFishingRodTiles", 8, 24, "fishing_rod.png"),
        ("RedFishingTilesSide", 16, 8, "red_fish_side.png"),
        ("RedFishingTilesFront", 16, 8, "red_fish_front.png"),
        ("RedFishingTilesBack", 16, 8, "red_fish_back.png"),
        ("PokeCenterFlashingMonitorAndHealBall", 8, 16, "heal_machine.png"),
        ("SSAnneSmokePuffTile", 8, 8, "smoke.png"),
    ];
    let mut fx_index = 0usize;
    while fx_index < ex_fx.len() {
        let spec = ex_fx[fx_index];
        let mut relative = String::from("fx/");
        relative.push_str(spec.3);
        if fd_raw_2bpp(
            save_grant,
            manifest,
            rom_data,
            spec.0,
            spec.1,
            spec.2,
            relative.as_str(),
            None,
            false,
            true,
            false,
        )
        .is_none()
        {
            return false;
        }
        fx_index += 1;
    }
    if !fd_extract_cut_tree(save_grant, manifest, rom_data) {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "BattleTransitionTile",
        8,
        8,
        "fx/battle_transition.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "PokedexTileGraphics",
        24,
        48,
        "fx/pokedex.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "HpBarAndStatusGraphics",
        120,
        16,
        "battle/font_battle_extra.png",
        None,
        false,
        true,
        false,
    )
    .is_none()
    {
        return false;
    }
    let ex_hud_labels: [&str; 3] = [
        "BattleHudTiles1",
        "BattleHudTiles2",
        "BattleHudTiles3",
    ];
    let mut hud_index = 0usize;
    while hud_index < ex_hud_labels.len() {
        let mut relative = String::from("battle/battle_hud_");
        relative.push_str(&json_build::jb_number(hud_index + 1));
        relative.push_str(".png");
        if fd_raw_1bpp(
            save_grant,
            manifest,
            rom_data,
            ex_hud_labels[hud_index],
            24,
            8,
            relative.as_str(),
            true,
        )
        .is_none()
        {
            return false;
        }
        hud_index += 1;
    }

    let (the_end_bank, the_end_address) = match fd_symbol(manifest, "TheEndGfx") {
        Some(found) => found,
        None => return false,
    };
    let interleaved = rom::rom_slice(rom_data, the_end_bank, the_end_address, 160);
    let mut reordered = Vec::with_capacity(160);
    reordered.resize(160, 0u8);
    let mut column = 0usize;
    while column < 5 {
        let mut offset = 0usize;
        while offset < 16 {
            reordered[column * 16 + offset] = interleaved[column * 32 + offset];
            reordered[(column + 5) * 16 + offset] = interleaved[column * 32 + 16 + offset];
            offset += 1;
        }
        column += 1;
    }
    let the_end_pixels = image::image_decode_2bpp(&reordered, 40, 16, false);
    if !fd_save_pixels(save_grant, "credits/the_end.png", &the_end_pixels, 40, 16) {
        return false;
    }
    if fd_raw_2bpp(
        save_grant,
        manifest,
        rom_data,
        "WorldMapTileGraphics",
        32,
        32,
        "townmap/tiles.png",
        None,
        false,
        false,
        false,
    )
    .is_none()
    {
        return false;
    }
    if fd_raw_1bpp(
        save_grant,
        manifest,
        rom_data,
        "TownMapCursor",
        16,
        16,
        "townmap/cursor.png",
        true,
    )
    .is_none()
    {
        return false;
    }
    let mut nest_art = String::new();
    if fd_symbol(manifest, "MonNestIcon").is_some() {
        if fd_raw_1bpp(
            save_grant,
            manifest,
            rom_data,
            "MonNestIcon",
            8,
            8,
            "townmap/nest.png",
            true,
        )
        .is_none()
        {
            return false;
        }
        let mut art = json_build::jb_object_begin();
        json_build::jb_object_add(
            &mut art,
            "path",
            &json_build::jb_string("assets/generated/townmap/nest.png"),
        );
        json_build::jb_object_add(&mut art, "width", &json_build::jb_number(8));
        json_build::jb_object_add(&mut art, "height", &json_build::jb_number(8));
        json_build::jb_object_end(&mut art);
        nest_art = art;
    }
    let mut up_arrow_art = String::new();
    if fd_symbol(manifest, "TownMapUpArrow").is_some() {
        if fd_raw_1bpp(
            save_grant,
            manifest,
            rom_data,
            "TownMapUpArrow",
            8,
            8,
            "townmap/up_arrow.png",
            true,
        )
        .is_none()
        {
            return false;
        }
        let mut art = json_build::jb_object_begin();
        json_build::jb_object_add(
            &mut art,
            "path",
            &json_build::jb_string("assets/generated/townmap/up_arrow.png"),
        );
        json_build::jb_object_add(&mut art, "width", &json_build::jb_number(8));
        json_build::jb_object_add(&mut art, "height", &json_build::jb_number(8));
        json_build::jb_object_end(&mut art);
        up_arrow_art = art;
    }

    let mut overrides = [
        fd_json_remove(""),
        fd_json_remove(""),
        fd_json_remove(""),
        fd_json_remove(""),
        fd_json_remove(""),
        fd_json_remove(""),
    ];
    let mut override_count = 0usize;
    if let Some(town_range) = fd_member_field(field, "townMap") {
        let town_map = &field[town_range.0..town_range.1];
        let town_start = json::jq_space_end(town_map, 0);
        if town_start < town_map.len() && town_map[town_start] == b'{' {
            let mut town_overrides = [fd_json_remove(""), fd_json_remove("")];
            let mut town_count = 0usize;
            if nest_art.len() > 0 {
                town_overrides[0] = fd_json_override("nest", nest_art);
                town_count = 1;
            } else if fd_member_field(town_map, "nest").is_some() {
                town_overrides[0] = fd_json_remove("nest");
                town_count = 1;
            }
            if up_arrow_art.len() > 0 {
                town_overrides[town_count] = fd_json_override("upArrow", up_arrow_art);
                town_count += 1;
            } else if fd_member_field(town_map, "upArrow").is_some() {
                town_overrides[town_count] = fd_json_remove("upArrow");
                town_count += 1;
            }
            overrides[override_count] = fd_json_override(
                "townMap",
                fd_patch_object(town_map, &town_overrides[..town_count]),
            );
            override_count += 1;
        }
    }

    let hidden = match fd_member_field(field, "hiddenExtras") {
        Some(found) => &field[found.0..found.1],
        None => return false,
    };
    let trash = match fd_member_field(hidden, "trashCans") {
        Some(found) => &hidden[found.0..found.1],
        None => return false,
    };
    let trash_json = match fd_build_trash_json(manifest, rom_data, trash) {
        Some(found) => found,
        None => return false,
    };
    let hidden_overrides = [fd_json_override("trashCans", trash_json)];
    overrides[override_count] = fd_json_override(
        "hiddenExtras",
        fd_patch_object(hidden, &hidden_overrides[..1]),
    );
    override_count += 1;
    overrides[override_count] = fd_json_override("tradeArt", trade_art);
    override_count += 1;
    if let Some(found) = yellow_pages {
        overrides[override_count] = fd_json_override("yellowPages", found);
        override_count += 1;
    } else if fd_member_field(field, "yellowPages").is_some() {
        overrides[override_count] = fd_json_remove("yellowPages");
        override_count += 1;
    }
    if let Some(found) = pikachu_pics {
        overrides[override_count] = fd_json_override("pikachu", found);
        override_count += 1;
    } else if fd_member_field(field, "pikachu").is_some() {
        overrides[override_count] = fd_json_remove("pikachu");
        override_count += 1;
    }
    overrides[override_count] = fd_json_override(
        "source",
        json_build::jb_string("canonical Pokemon Red ROM + bundled port metadata"),
    );
    override_count += 1;

    let patched = fd_patch_object(field, &overrides[..override_count]);
    let lua_text = lua_writer::jw_encode_json(patched.as_bytes());
    cache::cache_write(save_grant, "data/generated/field.lua", lua_text.as_bytes())
}

fn extract_cache_complete(save_grant: u64) -> bool {
    let names = [
        "data/generated/constants.lua",
        "data/generated/tilesets.lua",
        "data/generated/maps.lua",
        "data/generated/font.lua",
        "data/generated/sprites.lua",
        "data/generated/moves.lua",
        "data/generated/battle_anims.lua",
        "data/generated/items.lua",
        "data/generated/type_chart.lua",
        "data/generated/palettes.lua",
        "data/generated/icons.lua",
        "data/generated/pokemon.lua",
        "data/generated/trainers.lua",
        "data/generated/encounters.lua",
        "data/generated/text.lua",
        "data/generated/text_pointers.lua",
        "data/generated/trainer_headers.lua",
        "data/generated/field.lua",
        "data/generated/audio.lua",
    ];
    let mut index = 0usize;
    while index < names.len() {
        if !cache::cache_exists(save_grant, names[index]) {
            return false;
        }
        index += 1;
    }
    true
}

pub fn extract_run(save_grant: u64, rom_data: &[u8]) -> bool {
    let json_bytes = manifest_data::ROM_MANIFEST_JSON.as_bytes();
    let (format_start, format_end) = match ex_member_field(json_bytes, "format") {
        Some(found) => found,
        None => return false,
    };
    if format_end - format_start != 1 || json_bytes[format_start] != b'2' {
        return false;
    }
    if extract_cache_complete(save_grant) {
        return true;
    }
    let (constants_start, constants_end) = match ex_member_field(json_bytes, "constants") {
        Some(found) => found,
        None => return false,
    };
    let lua_text = lua_writer::jw_encode_json(&json_bytes[constants_start..constants_end]);
    if !cache::cache_write(save_grant, "data/generated/constants.lua", lua_text.as_bytes()) {
        return false;
    }
    if !ex_extract_tilesets(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_maps(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_font(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_sprites(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_moves(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_battle_anims(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_items(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_type_chart(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_palettes(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_icons(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_pokemon(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_trainers(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_encounters(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_text(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_field(save_grant, json_bytes, rom_data) {
        return false;
    }
    if !ex_extract_audio(save_grant, json_bytes, rom_data) {
        return false;
    }
    true
}
