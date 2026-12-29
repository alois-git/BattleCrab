//! One loaded `x_y.l2j` file of geodata.
//!
//! The file stays mapped into memory and is read directly. Only an index of where each
//! block starts is built, because blocks differ in length. [`Region::write_to`] writes the
//! region again with the changed cells.

use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;

/// `IBlock`/`IRegion` geometry constants.
pub const BLOCK_CELLS_X: i32 = 8;
pub const BLOCK_CELLS_Y: i32 = 8;
pub const BLOCK_CELLS: i32 = BLOCK_CELLS_X * BLOCK_CELLS_Y;
pub const REGION_BLOCKS_X: i32 = 256;
pub const REGION_BLOCKS_Y: i32 = 256;
pub const REGION_BLOCKS: i32 = REGION_BLOCKS_X * REGION_BLOCKS_Y;
pub const REGION_CELLS_X: i32 = REGION_BLOCKS_X * BLOCK_CELLS_X;
pub const REGION_CELLS_Y: i32 = REGION_BLOCKS_Y * BLOCK_CELLS_Y;

const TYPE_FLAT: u8 = 0;
const TYPE_COMPLEX: u8 = 1;
const TYPE_MULTILAYER: u8 = 2;

/// How far above a height a layer may be and still count as the ground there.
const BASE_LAYER_TOLERANCE: i32 = 26;

/// Region bytes: mmap'd from disk in production, owned for synthetic regions
/// in tests / the future geo editor.
enum Bytes {
    Mapped(memmap2::Mmap),
    Owned(Vec<u8>),
}

impl Bytes {
    fn as_slice(&self) -> &[u8] {
        match self {
            Bytes::Mapped(m) => m,
            Bytes::Owned(v) => v,
        }
    }
}

pub struct Region {
    bytes: Bytes,
    /// Where each block starts, at `((geo_x / 8) % 256) * 256 + (geo_y / 8) % 256`.
    block_offsets: Box<[u32]>,
}

impl Region {
    pub fn load(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        // SAFETY: the geodata files are opened read-only and never truncated
        // or rewritten while the server runs (read-only reference data).
        let mmap = unsafe { memmap2::Mmap::map(&file)? };
        Self::from_bytes(Bytes::Mapped(mmap))
    }

    /// Build a region from an in-memory `.l2j` image (tests, editor).
    pub fn from_owned(data: Vec<u8>) -> io::Result<Self> {
        Self::from_bytes(Bytes::Owned(data))
    }

    /// Checks all 65536 blocks and builds the index.
    fn from_bytes(bytes: Bytes) -> io::Result<Self> {
        let data = bytes.as_slice();
        let mut offsets = vec![0u32; REGION_BLOCKS as usize];
        let mut pos: usize = 0;
        let bad = |msg: &str| io::Error::new(io::ErrorKind::InvalidData, msg.to_string());
        for offset in offsets.iter_mut() {
            *offset = pos as u32;
            let &block_type = data.get(pos).ok_or_else(|| bad("truncated region file"))?;
            pos += 1;
            match block_type {
                TYPE_FLAT => pos += 2,
                TYPE_COMPLEX => pos += BLOCK_CELLS as usize * 2,
                TYPE_MULTILAYER => {
                    for _ in 0..BLOCK_CELLS {
                        let &layers = data.get(pos).ok_or_else(|| bad("truncated region file"))?;
                        // Such a layer count means that the file is damaged.
                        if layers == 0 || layers > 125 {
                            return Err(bad("invalid layer count in multilayer block"));
                        }
                        pos += 1 + layers as usize * 2;
                    }
                }
                _ => return Err(bad("invalid block type")),
            }
            if pos > data.len() {
                return Err(bad("truncated region file"));
            }
        }
        Ok(Self {
            bytes,
            block_offsets: offsets.into_boxed_slice(),
        })
    }

    fn i16_at(&self, pos: usize) -> i16 {
        let d = self.bytes.as_slice();
        i16::from_le_bytes([d[pos], d[pos + 1]])
    }

    fn block_index(geo_x: i32, geo_y: i32) -> usize {
        ((((geo_x / BLOCK_CELLS_X) % REGION_BLOCKS_X) * REGION_BLOCKS_Y)
            + ((geo_y / BLOCK_CELLS_Y) % REGION_BLOCKS_Y)) as usize
    }

    /// Where the block of this cell starts in the file.
    fn block_offset(&self, geo_x: i32, geo_y: i32) -> usize {
        self.block_offsets[Self::block_index(geo_x, geo_y)] as usize
    }

    fn cell_index(geo_x: i32, geo_y: i32) -> usize {
        ((geo_x % BLOCK_CELLS_X) * BLOCK_CELLS_Y + (geo_y % BLOCK_CELLS_Y)) as usize
    }

    /// Where the layer count of a multilayer cell is. The cells before it differ in length,
    /// so they must be walked through.
    fn multilayer_cell_offset(&self, block_data_start: usize, geo_x: i32, geo_y: i32) -> usize {
        let data = self.bytes.as_slice();
        let mut pos = block_data_start;
        for _ in 0..Self::cell_index(geo_x, geo_y) {
            pos += 1 + data[pos] as usize * 2;
        }
        pos
    }

    /// Whether the cell nearest to `world_z` can be left in every direction of `nswe`. Flat
    /// blocks are open in all directions.
    pub fn check_nearest_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32, nswe: u8) -> bool {
        let pos = self.block_offset(geo_x, geo_y);
        match self.bytes.as_slice()[pos] {
            TYPE_FLAT => true,
            TYPE_COMPLEX => {
                let data = self.i16_at(pos + 1 + Self::cell_index(geo_x, geo_y) * 2);
                (cell_nswe(data) & nswe) == nswe
            }
            _ => {
                let cell = self.multilayer_cell_offset(pos + 1, geo_x, geo_y);
                (cell_nswe(self.nearest_layer(cell, world_z)) & nswe) == nswe
            }
        }
    }

    /// The raw NSWE bits of the cell nearest to `world_z` (flat blocks are open
    /// in every direction). Used by the admin geo-editor to read the current
    /// value before OR/AND-ing an edited bit.
    pub fn nearest_nswe(&self, geo_x: i32, geo_y: i32, world_z: i32) -> u8 {
        let pos = self.block_offset(geo_x, geo_y);
        match self.bytes.as_slice()[pos] {
            TYPE_FLAT => super::NSWE_ALL,
            TYPE_COMPLEX => cell_nswe(self.i16_at(pos + 1 + Self::cell_index(geo_x, geo_y) * 2)),
            _ => {
                let cell = self.multilayer_cell_offset(pos + 1, geo_x, geo_y);
                cell_nswe(self.nearest_layer(cell, world_z))
            }
        }
    }

    /// The height of the layer nearest to `world_z`.
    pub fn nearest_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        let pos = self.block_offset(geo_x, geo_y);
        match self.bytes.as_slice()[pos] {
            TYPE_FLAT => self.i16_at(pos + 1) as i32,
            TYPE_COMPLEX => cell_height(self.i16_at(pos + 1 + Self::cell_index(geo_x, geo_y) * 2)),
            _ => {
                let cell = self.multilayer_cell_offset(pos + 1, geo_x, geo_y);
                cell_height(self.nearest_layer(cell, world_z))
            }
        }
    }

    pub fn is_multilayer(&self, geo_x: i32, geo_y: i32) -> bool {
        self.bytes.as_slice()[self.block_offset(geo_x, geo_y)] == TYPE_MULTILAYER
    }

    /// The highest layer that is at most 26 units above `world_z`, else the lowest layer.
    pub fn base_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        if !self.is_multilayer(geo_x, geo_y) {
            return self.nearest_z(geo_x, geo_y, world_z);
        }
        let cell = self.multilayer_cell_offset(self.block_offset(geo_x, geo_y) + 1, geo_x, geo_y);
        let heights = || self.layers(cell).map(cell_height);
        heights()
            .filter(|&height| height <= world_z + BASE_LAYER_TOLERANCE)
            .max()
            .or_else(|| heights().min())
            .unwrap_or(world_z)
    }

    /// The lowest layer at or above `world_z`, if any.
    pub fn upper_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> Option<i32> {
        if !self.is_multilayer(geo_x, geo_y) {
            return Some(self.nearest_z(geo_x, geo_y, world_z)).filter(|&height| height >= world_z);
        }
        let cell = self.multilayer_cell_offset(self.block_offset(geo_x, geo_y) + 1, geo_x, geo_y);
        self.layers(cell)
            .map(cell_height)
            .filter(|&height| height >= world_z)
            .min()
    }

    /// The highest layer at or below `world_z`, or `world_z` itself if there is none.
    pub fn next_lower_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        self.next_z(geo_x, geo_y, world_z, true)
    }

    /// The lowest layer at or above `world_z`, or `world_z` itself if there is none.
    pub fn next_higher_z(&self, geo_x: i32, geo_y: i32, world_z: i32) -> i32 {
        self.next_z(geo_x, geo_y, world_z, false)
    }

    /// The next height below `world_z` (`lower`) or above it. If there is none on that
    /// side, it is `world_z` itself.
    fn next_z(&self, geo_x: i32, geo_y: i32, world_z: i32, lower: bool) -> i32 {
        let clamped = |height: i32| {
            if lower {
                height.min(world_z)
            } else {
                height.max(world_z)
            }
        };
        let pos = self.block_offset(geo_x, geo_y);
        match self.bytes.as_slice()[pos] {
            TYPE_FLAT => clamped(self.i16_at(pos + 1) as i32),
            TYPE_COMPLEX => clamped(cell_height(
                self.i16_at(pos + 1 + Self::cell_index(geo_x, geo_y) * 2),
            )),
            _ => {
                let cell = self.multilayer_cell_offset(pos + 1, geo_x, geo_y);
                let mut best: Option<i32> = None;
                for layer in self.layers(cell) {
                    let layer_z = cell_height(layer);
                    if layer_z == world_z {
                        return layer_z;
                    }
                    let on_wanted_side = if lower {
                        layer_z < world_z
                    } else {
                        layer_z > world_z
                    };
                    let closer = best.is_none_or(|b| if lower { layer_z > b } else { layer_z < b });
                    if on_wanted_side && closer {
                        best = Some(layer_z);
                    }
                }
                best.unwrap_or(world_z)
            }
        }
    }

    /// The layer nearest to `world_z`. If two are equally near, the first one counts.
    fn nearest_layer(&self, cell_offset: usize, world_z: i32) -> i16 {
        let mut nearest_dz = 0;
        let mut nearest = 0i16;
        for (i, layer) in self.layers(cell_offset).enumerate() {
            let layer_z = cell_height(layer);
            if layer_z == world_z {
                return layer;
            }
            let dz = (layer_z - world_z).abs();
            if i == 0 || dz < nearest_dz {
                nearest_dz = dz;
                nearest = layer;
            }
        }
        nearest
    }

    fn layers(&self, cell_offset: usize) -> impl Iterator<Item = i16> + '_ {
        let count = self.bytes.as_slice()[cell_offset] as usize;
        (0..count).map(move |i| self.i16_at(cell_offset + 1 + i * 2))
    }

    // Writing the file

    /// Byte length of the block starting at `pos`, its type byte included.
    fn block_len(&self, pos: usize) -> usize {
        let data = self.bytes.as_slice();
        match data[pos] {
            TYPE_FLAT => 3,
            TYPE_COMPLEX => 1 + BLOCK_CELLS as usize * 2,
            _ => {
                let mut cur = pos + 1;
                for _ in 0..BLOCK_CELLS {
                    cur += 1 + data[cur] as usize * 2;
                }
                cur - pos
            }
        }
    }

    /// Writes the region in the `.l2j` format with the changed cells in `edits`, `(geo_x,
    /// geo_y, nearest_z)` to directions. Blocks without a change are copied as they are.
    ///
    /// A flat block has no directions of its own. If a direction in it is closed, it
    /// becomes a complex block.
    pub fn write_to(
        &self,
        out: &mut impl Write,
        edits: &HashMap<(i32, i32, i32), u8>,
    ) -> io::Result<()> {
        let mut by_block: HashMap<usize, Vec<((i32, i32, i32), u8)>> = HashMap::new();
        for (&key, &nswe) in edits {
            by_block
                .entry(Self::block_index(key.0, key.1))
                .or_default()
                .push((key, nswe));
        }
        let data = self.bytes.as_slice();
        for index in 0..REGION_BLOCKS as usize {
            let pos = self.block_offsets[index] as usize;
            match by_block.get(&index) {
                None => out.write_all(&data[pos..pos + self.block_len(pos)])?,
                Some(cells) => self.write_edited_block(out, pos, cells)?,
            }
        }
        Ok(())
    }

    /// One block with at least one edited cell, in the block's own format.
    fn write_edited_block(
        &self,
        out: &mut impl Write,
        pos: usize,
        cells: &[((i32, i32, i32), u8)],
    ) -> io::Result<()> {
        let data = self.bytes.as_slice();
        // The edit (if any) that lands on cell `index` of this block.
        let edit_at = |index: usize| {
            cells
                .iter()
                .find(|((gx, gy, _), _)| Self::cell_index(*gx, *gy) == index)
                .copied()
        };
        match data[pos] {
            TYPE_FLAT => {
                let height = self.i16_at(pos + 1);
                // If everything is still open, the block can stay flat.
                if cells.iter().all(|&(_, nswe)| nswe == super::NSWE_ALL) {
                    return out.write_all(&data[pos..pos + 3]);
                }
                out.write_all(&[TYPE_COMPLEX])?;
                for index in 0..BLOCK_CELLS as usize {
                    let nswe = edit_at(index).map_or(super::NSWE_ALL, |(_, nswe)| nswe);
                    out.write_all(&encode_cell(height, nswe).to_le_bytes())?;
                }
                Ok(())
            }
            TYPE_COMPLEX => {
                out.write_all(&[TYPE_COMPLEX])?;
                for index in 0..BLOCK_CELLS as usize {
                    let mut cell = self.i16_at(pos + 1 + index * 2);
                    if let Some((_, nswe)) = edit_at(index) {
                        cell = with_nswe(cell, nswe);
                    }
                    out.write_all(&cell.to_le_bytes())?;
                }
                Ok(())
            }
            _ => {
                out.write_all(&[TYPE_MULTILAYER])?;
                let mut cur = pos + 1;
                for index in 0..BLOCK_CELLS as usize {
                    let count = data[cur] as usize;
                    out.write_all(&[count as u8])?;
                    let edit = edit_at(index);
                    let mut patched = false;
                    for i in 0..count {
                        let mut layer = self.i16_at(cur + 1 + i * 2);
                        // The key of the change holds the height of the layer it belongs
                        // to. The first layer with that height is changed.
                        if let Some(((.., z), nswe)) = edit
                            && !patched
                            && cell_height(layer) == z
                        {
                            layer = with_nswe(layer, nswe);
                            patched = true;
                        }
                        out.write_all(&layer.to_le_bytes())?;
                    }
                    cur += 1 + count * 2;
                }
                Ok(())
            }
        }
    }

    /// Writes the region to a file and replaces an old one. Returns whether it worked.
    pub fn save_to_file(&self, path: &Path, edits: &HashMap<(i32, i32, i32), u8>) -> bool {
        if path.exists() && std::fs::remove_file(path).is_err() {
            return false;
        }
        let Ok(file) = File::create(path) else {
            return false;
        };
        let mut out = io::BufWriter::new(file);
        self.write_to(&mut out, edits).is_ok() && out.flush().is_ok()
    }
}

/// Packs a cell as in the files: twice the height in bits 4 to 15, the directions in the
/// low 4 bits. Heights are multiples of 8.
pub(crate) fn encode_cell(height: i16, nswe: u8) -> i16 {
    (((height as i32) << 1) as i16 & !0x000F) | nswe as i16
}

/// Replaces the directions of a packed cell and keeps its height.
fn with_nswe(cell: i16, nswe: u8) -> i16 {
    (cell & !0x000F) | nswe as i16
}

/// Low 4 bits of a complex/multilayer cell short: NSWE mask.
fn cell_nswe(data: i16) -> u8 {
    (data & 0x000F) as u8
}

/// The height of a packed cell in world units.
fn cell_height(data: i16) -> i32 {
    ((data & !0x000F) >> 1) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::NSWE_ALL;

    /// Heights in the file are multiples of 8. See the packing of a cell.
    #[test]
    fn cell_encoding_round_trips() {
        for h in [-16384, -3480, -8, 0, 8, 1000, 16376] {
            let cell = encode_cell(h, 0b1010);
            assert_eq!(cell_height(cell), h as i32, "height {h}");
            assert_eq!(cell_nswe(cell), 0b1010);
        }
    }

    #[test]
    fn flat_complex_and_multilayer_blocks_answer_queries() {
        // Region image: block 0 flat at z=-100, block 1 complex (all cells
        // z=48, NSWE_ALL), block 2 multilayer (cell 0 has layers z=0 and
        // z=1000, rest single-layer z=0), remaining blocks flat z=0.
        let mut img = Vec::new();
        img.push(0u8); // flat
        img.extend_from_slice(&(-100i16).to_le_bytes());
        img.push(1u8); // complex
        for _ in 0..BLOCK_CELLS {
            img.extend_from_slice(&encode_cell(48, NSWE_ALL).to_le_bytes());
        }
        img.push(2u8); // multilayer
        img.push(2u8); // cell 0: two layers
        img.extend_from_slice(&encode_cell(0, NSWE_ALL).to_le_bytes());
        img.extend_from_slice(&encode_cell(1000, NSWE_ALL).to_le_bytes());
        for _ in 1..BLOCK_CELLS {
            img.push(1u8);
            img.extend_from_slice(&encode_cell(0, NSWE_ALL).to_le_bytes());
        }
        for _ in 3..REGION_BLOCKS {
            img.push(0u8);
            img.extend_from_slice(&0i16.to_le_bytes());
        }
        let region = Region::from_owned(img).unwrap();

        // Block 0 = geo cells (0..8, 0..8): flat.
        assert_eq!(region.nearest_z(0, 0, 12345), -100);
        assert!(region.check_nearest_nswe(0, 0, 0, NSWE_ALL));
        assert_eq!(
            region.next_lower_z(0, 0, -200),
            -200,
            "flat above worldZ → worldZ"
        );
        assert_eq!(region.next_higher_z(0, 0, -200), -100);

        // Block 1 = geo cells x 0..8, y 8..16 (blocks are laid out y-minor).
        assert_eq!(region.nearest_z(3, 9, 0), 48);
        assert_eq!(region.next_higher_z(3, 9, 60), 60);

        // Block 2 = geo cells x 0..8, y 16..24; cell (0,16) is dual-layer.
        assert_eq!(region.nearest_z(0, 16, 900), 1000, "picks the closer layer");
        assert_eq!(region.nearest_z(0, 16, 100), 0);
        assert_eq!(region.next_higher_z(0, 16, 10), 1000);
        assert_eq!(region.next_lower_z(0, 16, 900), 0);
        // Both layers are equally far away, so the first one counts.
        assert_eq!(region.nearest_z(0, 16, 500), 0);
    }

    /// The three-block image the save tests edit: block 0 flat at z=-100,
    /// block 1 complex (all cells z=48, open), block 2 multilayer with a
    /// two-layer cell 0 (z=0 and z=1000); the rest flat at z=0.
    fn mixed_region_image() -> Vec<u8> {
        let mut img = Vec::new();
        img.push(TYPE_FLAT);
        img.extend_from_slice(&(-100i16).to_le_bytes());
        img.push(TYPE_COMPLEX);
        for _ in 0..BLOCK_CELLS {
            img.extend_from_slice(&encode_cell(48, NSWE_ALL).to_le_bytes());
        }
        img.push(TYPE_MULTILAYER);
        img.push(2u8);
        img.extend_from_slice(&encode_cell(0, NSWE_ALL).to_le_bytes());
        img.extend_from_slice(&encode_cell(1000, NSWE_ALL).to_le_bytes());
        for _ in 1..BLOCK_CELLS {
            img.push(1u8);
            img.extend_from_slice(&encode_cell(0, NSWE_ALL).to_le_bytes());
        }
        for _ in 3..REGION_BLOCKS {
            img.push(TYPE_FLAT);
            img.extend_from_slice(&0i16.to_le_bytes());
        }
        img
    }

    fn written(region: &Region, edits: &[((i32, i32, i32), u8)]) -> Vec<u8> {
        let map: HashMap<(i32, i32, i32), u8> = edits.iter().copied().collect();
        let mut out = Vec::new();
        region.write_to(&mut out, &map).expect("write");
        out
    }

    #[test]
    fn unedited_region_round_trips_byte_for_byte() {
        let img = mixed_region_image();
        let region = Region::from_owned(img.clone()).unwrap();
        assert_eq!(written(&region, &[]), img);
    }

    /// The height must survive the change of the directions.
    #[test]
    fn complex_cell_edit_patches_only_the_nswe_nibble() {
        let region = Region::from_owned(mixed_region_image()).unwrap();
        // Block 1 = geo cells x 0..8, y 8..16; cell (3, 9) is index 3*8+1 = 25.
        let edited = written(&region, &[((3, 9, 48), NSWE_ALL & !crate::geo::NSWE_NORTH)]);
        let reloaded = Region::from_owned(edited.clone()).unwrap();
        assert_eq!(reloaded.nearest_z(3, 9, 0), 48, "height preserved");
        assert_eq!(
            reloaded.nearest_nswe(3, 9, 0),
            NSWE_ALL & !crate::geo::NSWE_NORTH
        );
        // Its neighbours in the same block are untouched.
        assert_eq!(reloaded.nearest_nswe(3, 10, 0), NSWE_ALL);
        assert_eq!(
            edited.len(),
            mixed_region_image().len(),
            "same block layout"
        );
    }

    /// A flat block cannot store a closed direction.
    #[test]
    fn flat_block_is_promoted_to_complex_by_a_disable() {
        let region = Region::from_owned(mixed_region_image()).unwrap();
        let edited = written(
            &region,
            &[((2, 3, -100), NSWE_ALL & !crate::geo::NSWE_WEST)],
        );
        assert_eq!(edited[0], TYPE_COMPLEX, "block 0 promoted");
        let reloaded = Region::from_owned(edited).unwrap();
        assert_eq!(
            reloaded.nearest_nswe(2, 3, 0),
            NSWE_ALL & !crate::geo::NSWE_WEST
        );
        // A flat block stores any height, but a complex cell only multiples of 8, so -100
        // becomes -104.
        assert_eq!(reloaded.nearest_z(2, 3, 0), -104);
        // Every other cell of the promoted block stays open at that height.
        assert_eq!(reloaded.nearest_nswe(0, 0, 0), NSWE_ALL);
        assert_eq!(reloaded.nearest_z(0, 0, 0), -104);
    }

    /// A flat block is already open in every direction.
    #[test]
    fn flat_block_survives_an_enable_only_edit() {
        let img = mixed_region_image();
        let region = Region::from_owned(img.clone()).unwrap();
        assert_eq!(written(&region, &[((2, 3, -100), NSWE_ALL)]), img);
    }

    /// The key of a change holds the height of its layer, so the other layer of the cell
    /// stays the same.
    #[test]
    fn multilayer_edit_patches_only_the_keyed_layer() {
        let region = Region::from_owned(mixed_region_image()).unwrap();
        // Block 2 = geo cells x 0..8, y 16..24; cell (0, 16) has both layers.
        let edited = written(
            &region,
            &[((0, 16, 1000), NSWE_ALL & !crate::geo::NSWE_EAST)],
        );
        let reloaded = Region::from_owned(edited).unwrap();
        assert_eq!(
            reloaded.nearest_nswe(0, 16, 1000),
            NSWE_ALL & !crate::geo::NSWE_EAST,
            "the z=1000 layer lost its east exit"
        );
        assert_eq!(
            reloaded.nearest_nswe(0, 16, 0),
            NSWE_ALL,
            "the z=0 layer is untouched"
        );
        assert_eq!(reloaded.nearest_z(0, 16, 900), 1000, "layer heights intact");
    }

    #[test]
    fn corrupt_region_is_rejected() {
        assert!(Region::from_owned(vec![]).is_err());
        assert!(Region::from_owned(vec![7]).is_err(), "unknown block type");
        // Multilayer with a zero layer count.
        assert!(Region::from_owned(vec![2, 0]).is_err());
    }
}
