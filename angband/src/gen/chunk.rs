#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::cave::cave_new;
use crate::player::types::ChunkId;
use crate::types::state::{ChunkList, GameData, GameState};

/// Save the terrain and square flags in a new chunk with independent storage.
/// Port of `src/gen-chunk.c:chunk_write:46-62`.
pub fn chunk_write(
    game_data: &GameData,
    game_state: &mut GameState,
    c: ChunkId,
) -> Option<ChunkId> {
    let source = game_state.chunk(c)?;
    let saved = cave_new(game_data, game_state, source.height, source.width)?;
    let [source, snapshot] = game_state
        .chunk_pair_mut(c, saved)
        .expect("the source and newly allocated snapshot are live");
    for (source_row, snapshot_row) in source.squares.iter().zip(&mut snapshot.squares) {
        for (original, copied) in source_row.iter().zip(snapshot_row) {
            copied.feat = original.feat;
            copied.info = original.info;
        }
    }
    Some(saved)
}

/// Append a live chunk ID to the saved level list in insertion order.
/// Port of `src/gen-chunk.c:chunk_list_add:69-79`.
pub fn chunk_list_add(chunk_list: &mut ChunkList, c: ChunkId) {
    chunk_list.ids.push(c);
}

fn saved_chunk_position(
    chunk_list: &ChunkList,
    game_state: &GameState,
    name: &CStr,
) -> Option<usize> {
    chunk_list.ids.iter().position(|&id| {
        game_state
            .chunk(id)
            .and_then(|chunk| chunk.name.as_deref())
            .map(str::as_bytes)
            == Some(name.to_bytes())
    })
}

/// Remove the first matching saved entry. The game arena still owns its chunk.
/// Port of `src/gen-chunk.c:chunk_list_remove:86-107`.
pub fn chunk_list_remove(
    chunk_list: &mut ChunkList,
    game_state: &GameState,
    name: Option<&CStr>,
) -> bool {
    let Some(index) = name.and_then(|name| saved_chunk_position(chunk_list, game_state, name))
    else {
        return false;
    };
    chunk_list.ids.remove(index);
    true
}

/// Find the first saved chunk with the given name.
/// Port of `src/gen-chunk.c:chunk_find_name:114-123`.
pub fn chunk_find_name(
    chunk_list: &ChunkList,
    game_state: &GameState,
    name: Option<&CStr>,
) -> Option<ChunkId> {
    let index = saved_chunk_position(chunk_list, game_state, name?)?;
    Some(chunk_list.ids[index])
}

/// Rotate, reflect, then translate a point in a rectangular chunk.
/// Port of `src/gen-chunk.c:symmetry_transform:169-193`.
pub fn symmetry_transform(
    grid: Option<&mut crate::types::misc::Loc>,
    y0: i32,
    x0: i32,
    height: i32,
    width: i32,
    rotate: i32,
    reflect: bool,
) {
    let grid = grid.expect("chunk transform has a grid");
    let mut rotated_height = height;
    let mut rotated_width = width;
    for _ in 0..rotate % 4 {
        let x = grid.x;
        grid.x = rotated_height - 1 - grid.y;
        grid.y = x;
        std::mem::swap(&mut rotated_height, &mut rotated_width);
    }
    if reflect {
        grid.x = rotated_width - 1 - grid.x;
    }
    grid.y += y0;
    grid.x += x0;
}

#[test]
fn chunk_symmetry_matches_pinned_c_coordinates() {
    use crate::base::types::loc;

    let mut rows = include_str!("../../../parity/tests/fixtures/chunk-symmetry.tsv").lines();
    assert_eq!(
        rows.next(),
        Some("height\twidth\tx\ty\tdx\tdy\tturns\treflect\tout_x\tout_y")
    );
    for row in rows {
        let fields: [i32; 10] = row
            .split('\t')
            .map(|column| column.parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let [height, width, x, y, dx, dy, turns, reflect, out_x, out_y] = fields;
        let mut grid = loc(x, y);
        symmetry_transform(Some(&mut grid), dy, dx, height, width, turns, reflect != 0);
        assert_eq!(grid, loc(out_x, out_y), "{row}");
    }
}

// BEGIN GENERATED SIGNATURE STUBS

/// Find a chunk by pointer
/// \param c the actual pointer to the sought chunk
/// \return if it was found
/// Port of `src/gen-chunk.c:chunk_find:130-138`.
pub fn chunk_find(
    chunk_list: &mut crate::types::state::ChunkList,
    game_state: &crate::types::state::GameState,
    c: Option<
        &mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
    >,
) -> bool {
    todo!()
}
/// Find the saved chunk adjacent to a given depth.
///
/// \param depth is the depth to use.
/// \param above if true, finds the chunk immediately above the given depth.
/// Otherwise, finds the chunk immediately below that depth.
/// Port of `src/gen-chunk.c:chunk_find_adjacent:147-156`.
pub fn chunk_find_adjacent<'a>(
    chunk_list: &'a mut crate::types::state::ChunkList,
    game_state: &'a crate::types::state::GameState,
    depth: i32,
    above: bool,
) -> Option<&'a mut crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>>
{
    todo!()
}
/// Select a random symmetry transformation subject to certain constraints.
/// \param height Is the height of the piece to transform.
/// \param width Is the width of the piece to transform.
/// \param flags Is a bitwise-or of one or more of SYMTR_FLAG_NONE,
/// SYMTR_FLAG_NO_ROT (disallow 90 and 270 degree rotation and 180 degree
/// rotation if not accompanied by a horizontal reflection - equivalent to a
/// vertical reflection), SYMTR_FLAG_NO_REF (forbid horizontal reflection), and
/// SYMTR_FLAG_FORCE_REF (force horizontal reflection).  If flags
/// includes both SYMTR_FLAG_NO_REF and SYMTR_FLAG_FORCE_REF, the former takes
/// precedence.
/// \param transpose_weight Is the probability weight to use for transformations
/// that include a tranposition (90 degree rotation, 270 degree rotation,
/// 90 degree rotation + horizontal reflection, 270 degree rotation + horizontal
/// reflection).  Coerced to be in the range of [0, SYMTR_MAX_WEIGHT] where 0
/// means forbidding such transformations.
/// \param rotate *rotate is set to the number of 90 degree clockwise rotations
/// to perform for the random transform.
/// \param reflect *reflect is set to whether the random transform includes a
/// horizontal reflection.
/// \param theight If theight is not NULL, *theight is set to the height of the
/// piece after applying the transform.
/// \param twidth If twidth is not NULL, *twidth is set to the width of the
/// piece after applying the transform.
/// Port of `src/gen-chunk.c:get_random_symmetry_transform:220-308`.
pub fn get_random_symmetry_transform(
    rng: &mut crate::types::state::Rng,
    height: i32,
    width: i32,
    flags: i32,
    transpose_weight: i32,
    rotate: Option<&mut i32>,
    reflect: Option<&mut bool>,
    theight: Option<&mut i32>,
    twidth: Option<&mut i32>,
) {
    todo!()
}
/// Select a weight for transforms that involve transpositions so that
/// such transforms are forbidden if width >= 2 * height and the probability of
/// such a transform increases as height / width up to a maximum of
/// SYMTR_MAX_WEIGHT when the height is greater than or equal to the width.
/// That's so transformed pieces will usually fit well into the aspect ratio
/// of generated levels.
/// \param height Is the height of the piece being transformed.
/// \param width Is the width of the piece being transformed.
/// Port of `src/gen-chunk.c:calc_default_transpose_weight:320-324`.
pub fn calc_default_transpose_weight(height: i32, width: i32) -> i32 {
    todo!()
}
/// Write a chunk, transformed, to a given offset in another chunk.
///
/// This function assumes that it is being called at level generation, when
/// there has been no interaction between the player and the level, monsters
/// have not been activated, all monsters are in only one group, and objects
/// are in their original positions.
///
/// \param dest the chunk where the copy is going
/// \param p is the player; if the player is in the chunk being copied, the
/// player's position will be updated to be the player's location in the
/// destination
/// \param source the chunk being copied
/// \param y0 transformation parameters  - see symmetry_transform()
/// \param x0 transformation parameters  - see symmetry_transform()
/// \param rotate transformation parameters  - see symmetry_transform()
/// \param reflect transformation parameters  - see symmetry_transform()
/// \return success - fails if the copy would not fit in the destination chunk
/// Rust ownership signature.
/// Port of `src/gen-chunk.c:chunk_copy:345-506`.
pub fn chunk_copy(
    game_data: &crate::types::state::GameData,
    game_state: &mut crate::types::state::GameState,
    log: &mut dyn crate::base::util::Log,
    dest: crate::player::types::ChunkId,
    p: Option<&mut crate::player::types::Player>,
    source: crate::player::types::ChunkId,
    y0: i32,
    x0: i32,
    rotate: i32,
    reflect: bool,
) -> bool {
    todo!()
}
/// Validate that the chunk contains no NULL objects.
/// Only checks for nonzero tval.
/// \param c is the chunk to validate.
/// Rust ownership signature.
/// Port of `src/gen-chunk.c:chunk_validate_objects:514-531`.
pub fn chunk_validate_objects(
    c: &crate::types::cave::Chunk<crate::obj::types::Object, crate::mon::types::Monster>,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
