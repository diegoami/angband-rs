#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use std::ffi::CStr;

use crate::base::types::loc;
use crate::base::util::Log;
use crate::cave::{cave_monster, cave_new, object_lists_check_integrity};
use crate::mon::group::monster_groups_verify;
use crate::mon::make::add_to_monster_rating;
use crate::mon::types::{Monster, MonsterGroupType};
use crate::obj::types::Object;
use crate::player::types::{ChunkId, Player};
use crate::types::cave::Chunk;
use crate::types::misc::{Loc, ObjectId};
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

fn update_object_pile(
    objects: &mut [Option<Object>],
    head: Option<ObjectId>,
    mut update: impl FnMut(&mut Object),
) {
    let mut next = head;
    while let Some(id) = next {
        let object = objects[usize::from(id.0)]
            .as_mut()
            .expect("an occupied object pile slot");
        update(object);
        next = object.next;
    }
}

/// Move the contents of a source chunk into the corresponding destination grids.
/// Port of `src/gen-chunk.c:chunk_copy:345-506`.
pub fn chunk_copy(
    game_data: &GameData,
    game_state: &mut GameState,
    log: &mut dyn Log,
    dest: ChunkId,
    mut p: Option<&mut Player>,
    source: ChunkId,
    y0: i32,
    x0: i32,
    rotate: i32,
    reflect: bool,
) -> bool {
    let dest_id = dest;
    let Some([dest, source]) = game_state.chunk_pair_mut(dest, source) else {
        return false;
    };
    let (height, width) = (source.height, source.width);
    let fits = |height: i32, width: i32| {
        y0 >= 0
            && x0 >= 0
            && height.checked_add(y0).is_some_and(|end| end <= dest.height)
            && width.checked_add(x0).is_some_and(|end| end <= dest.width)
    };
    // The pinned bounds test uses unrotated dimensions. Check the actual
    // footprint as well so an accepted rotation cannot index beyond the map.
    if !fits(height, width) || (matches!(rotate % 4, 1 | 3) && !fits(width, height)) {
        return false;
    }
    let Some(mon_offset) = dest.mon_max.checked_sub(1) else {
        return false;
    };
    let Some(mon_max) = dest.mon_max.checked_add(source.mon_max) else {
        return false;
    };
    let obj_offset = dest.obj_max;
    let Some(obj_max) = obj_offset
        .checked_add(source.obj_max)
        .and_then(|max| max.checked_add(1))
    else {
        return false;
    };
    let group_offset = dest
        .monster_groups
        .iter()
        .rposition(Option::is_some)
        .unwrap_or(0);
    let group_limit = dest.monster_groups.len().saturating_sub(group_offset);
    if source
        .monster_groups
        .iter()
        .skip(group_limit)
        .any(Option::is_some)
        || source
            .monsters
            .iter()
            .enumerate()
            .skip(1)
            .take(usize::from(source.mon_max.saturating_sub(1)))
            .any(|(index, monster)| {
                monster
                    .as_ref()
                    .is_some_and(|monster| monster.race.is_some())
                    && (index + usize::from(mon_offset) >= dest.monsters.len()
                        || i16::try_from(index + usize::from(mon_offset)).is_err())
            })
        || dest
            .objects
            .try_reserve((usize::from(obj_max) + 1).saturating_sub(dest.objects.len()))
            .is_err()
    {
        return false;
    }

    let transform = |mut grid: Loc| {
        symmetry_transform(Some(&mut grid), y0, x0, height, width, rotate, reflect);
        grid
    };
    let object_slot = |id: ObjectId| ObjectId(obj_offset + id.0);
    for (y, row) in source.squares.iter_mut().enumerate() {
        for (x, original) in row.iter_mut().enumerate() {
            let grid = transform(loc(x as i32, y as i32));
            let square = &mut dest.squares[grid.y as usize][grid.x as usize];
            square.feat = original.feat;
            square.info = original.info;
            if let Some(head) = original.obj.take() {
                square.obj = Some(object_slot(head));
                update_object_pile(&mut source.objects, Some(head), |object| object.grid = grid);
            }
            if let Some(mut head) = original.trap.take() {
                let mut next = Some(head.as_mut());
                while let Some(trap) = next {
                    trap.grid = grid;
                    next = trap.next.as_deref_mut();
                }
                square.trap = Some(head);
            }
            if original.mon == -1 {
                square.mon = -1;
                if let Some(player) = p.as_deref_mut() {
                    player.grid = grid;
                }
            }
        }
    }

    let mon_offset = i32::from(mon_offset);
    dest.mon_max = mon_max;
    dest.mon_cnt += source.mon_cnt;
    dest.num_repro += source.num_repro;
    for (index, original) in source
        .monsters
        .iter_mut()
        .enumerate()
        .take(usize::from(source.mon_max))
        .skip(1)
    {
        let Some(original) = original.as_mut().filter(|monster| monster.race.is_some()) else {
            continue;
        };
        let mut copied = original.clone();
        copied.midx += mon_offset;
        copied.grid = transform(copied.grid);
        let monster_index = copied.midx as i16;
        dest.squares[copied.grid.y as usize][copied.grid.x as usize].mon = monster_index;
        update_object_pile(&mut source.objects, original.held_obj.take(), |object| {
            object.held_m_idx = monster_index;
        });
        if let Some(id) = original.mimicked_obj.take() {
            source.objects[usize::from(id.0)]
                .as_mut()
                .expect("a mimicked object is listed")
                .mimicking_m_idx = monster_index;
        }
        copied.held_obj = copied.held_obj.map(object_slot);
        copied.mimicked_obj = copied.mimicked_obj.map(object_slot);
        dest.monsters[index + mon_offset as usize] = Some(copied);
    }

    for (index, group) in source
        .monster_groups
        .iter_mut()
        .enumerate()
        .take(group_limit)
        .skip(1)
    {
        dest.monster_groups[index + group_offset] = group.take().map(|mut group| {
            group.index += group_offset as i32;
            group.leader += mon_offset;
            for id in &mut group.member_list {
                id.0 += mon_offset as i16;
                let monster = dest.monsters[id.0 as usize]
                    .as_mut()
                    .expect("a listed group member");
                assert_eq!(i32::from(id.0), monster.midx);
                monster.group_info[MonsterGroupType::PRIMARY_GROUP as usize].index +=
                    group_offset as i32;
            }
            group
        });
    }
    monster_groups_verify(game_data, log, dest);

    dest.objects.resize_with(usize::from(obj_max) + 1, || None);
    for (index, object) in source
        .objects
        .iter_mut()
        .take(usize::from(source.obj_max) + 1)
        .enumerate()
    {
        let new_index = obj_offset + index as u16;
        dest.objects[usize::from(new_index)] = object.take().map(|mut object| {
            object.oidx = new_index;
            object.prev = object.prev.map(object_slot);
            object.next = object.next.map(object_slot);
            object
        });
    }
    dest.obj_max = obj_max;
    source.obj_max = 1;

    for (count, &addition) in dest.feat_count.iter_mut().zip(&source.feat_count) {
        *count += addition;
    }
    dest.obj_rating = dest.obj_rating.saturating_add(source.obj_rating);
    add_to_monster_rating(dest, source.mon_rating);
    dest.good_item |= source.good_item;
    object_lists_check_integrity(
        game_state,
        p.as_deref().unwrap_or(&Player::default()),
        dest_id,
        None,
    );
    true
}

/// Assert that floor and held objects on the map have classified types.
/// Port of `src/gen-chunk.c:chunk_validate_objects:514-531`.
pub fn chunk_validate_objects(c: &Chunk<Object, Monster>) {
    let validate_pile = |mut next| {
        while let Some(id) = next {
            let object = c.object(id).expect("an occupied object pile slot");
            debug_assert_ne!(object.tval, 0);
            next = object.next;
        }
    };
    for row in &c.squares {
        for square in row {
            validate_pile(square.obj);
            if let Some(monster) = cave_monster(c, i32::from(square.mon)) {
                validate_pile(monster.held_obj);
            }
        }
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
// END GENERATED SIGNATURE STUBS
