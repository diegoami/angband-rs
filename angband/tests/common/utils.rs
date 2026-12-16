//! `test-utils.h` and `test-utils.c` at the pin.
//!
//! The C utilities call engine functions which belong to later modules. These
//! traits are the test-side adapters; the loops, path selection and call order
//! are ported here, while the real backend is supplied with those modules.

use angband::list::origins::ORIGIN_DROP;
use angband::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use angband::mon::types::{MonsterGroupInfo, MonsterGroupRole};
use angband::types::misc::Loc;

pub const PATH_SEP: char = '/';

/// Conditional `test-utils.c:init_sound_sdl:23-26`: a no-op test hook returns
/// C success without initializing a frontend. The real frontend is not linked.
pub fn init_sound_sdl<T>(_hooks: &mut T, _argc: i32, _argv: &[&str]) -> i32 {
    0
}

/// Conditional `test-utils.c:init_sound_win:33-38`, with the same test-only
/// success contract on the Windows-only C path.
pub fn init_sound_win<T>(_hooks: &mut T, _argc: i32, _argv: &[&str]) -> i32 {
    0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilePaths {
    pub config: String,
    pub lib: String,
    pub data: String,
}

impl FilePaths {
    pub fn new(config: &str, lib: &str, data: &str) -> Self {
        Self {
            config: Self::c_buffer(config),
            lib: Self::c_buffer(lib),
            data: Self::c_buffer(data),
        }
    }

    /// The three C arrays are `char[512]`, so their copies hold at most 511
    /// bytes. This API's strings are UTF-8; a non-ASCII boundary is backed off
    /// to a complete scalar rather than creating invalid Rust text.
    fn c_buffer(path: &str) -> String {
        if path.len() < 512 {
            return path.to_owned();
        }
        let mut end = 511;
        while !path.is_char_boundary(end) {
            end -= 1;
        }
        path[..end].to_owned()
    }

    fn with_separator(path: &str) -> String {
        if path.ends_with(PATH_SEP) || path.len() >= 511 {
            path.to_owned()
        } else {
            format!("{path}{PATH_SEP}")
        }
    }

    pub fn terminated(self) -> Self {
        Self {
            config: Self::with_separator(&self.config),
            lib: Self::with_separator(&self.lib),
            data: Self::with_separator(&self.data),
        }
    }
}

/// Engine calls used by `set_file_paths()` and `read_edit_files()`.
pub trait TestBackend {
    fn init_file_paths(&mut self, paths: &FilePaths) -> Result<(), String>;
    fn init_game_constants(&mut self) -> Result<(), String>;
    fn init_arrays(&mut self) -> Result<(), String>;
}

/// Port of `test-utils.c:set_file_paths:44-76`.
pub fn set_file_paths<B: TestBackend>(
    backend: &mut B,
    defaults: &FilePaths,
    test_default: Option<&str>,
    forcepath: bool,
) -> Result<(), String> {
    let paths = match (test_default, forcepath) {
        (Some(test), false) => FilePaths::new(test, test, test),
        _ => defaults.clone(),
    }
    .terminated();
    backend.init_file_paths(&paths)
}

/// Port of `test-utils.c:read_edit_files:81-85`, preserving call order.
pub fn read_edit_files<B: TestBackend>(
    backend: &mut B,
    defaults: &FilePaths,
    test_default: Option<&str>,
    forcepath: bool,
) -> Result<(), String> {
    set_file_paths(backend, defaults, test_default, forcepath)?;
    backend.init_game_constants()?;
    backend.init_arrays()
}

/// Engine calls used by `t_build_arena` and `t_add_monster`.
pub trait ArenaBackend {
    type Chunk;

    /// The C `z_info->dungeon_hgt`/`dungeon_wid` values.
    fn default_dimensions(&self) -> (i32, i32);
    fn cave_new(&mut self, height: i32, width: i32) -> Result<Self::Chunk, String>;
    fn square_set_feat(
        &mut self,
        chunk: &mut Self::Chunk,
        grid: Loc,
        feature: i32,
    ) -> Result<(), String>;
}

/// Port of `test-utils.c:t_build_arena:87-109`. Zero dimensions use z_info's
/// defaults. Every square becomes floor before the two perimeter loops.
pub fn t_build_arena<B: ArenaBackend>(
    backend: &mut B,
    height: i32,
    width: i32,
) -> Result<B::Chunk, String> {
    let defaults = backend.default_dimensions();
    let height = if height == 0 { defaults.0 } else { height };
    let width = if width == 0 { defaults.1 } else { width };
    let mut chunk = backend.cave_new(height, width)?;
    for y in 0..height {
        for x in 0..width {
            backend.square_set_feat(&mut chunk, Loc { x, y }, FEAT_FLOOR)?;
        }
    }
    for y in 0..height {
        backend.square_set_feat(&mut chunk, Loc { x: 0, y }, FEAT_PERM)?;
        backend.square_set_feat(&mut chunk, Loc { x: width - 1, y }, FEAT_PERM)?;
    }
    for x in 0..width {
        backend.square_set_feat(&mut chunk, Loc { x, y: 0 }, FEAT_PERM)?;
        backend.square_set_feat(&mut chunk, Loc { x, y: height - 1 }, FEAT_PERM)?;
    }
    Ok(chunk)
}

pub trait MonsterBackend: ArenaBackend {
    type Race;
    type Monster;

    fn lookup_monster(&mut self, race: &str) -> Option<Self::Race>;
    #[allow(clippy::too_many_arguments)]
    fn place_new_monster(
        &mut self,
        chunk: &mut Self::Chunk,
        grid: Loc,
        race: Self::Race,
        as_unique: bool,
        allow_group: bool,
        group_info: MonsterGroupInfo,
        origin: i32,
    ) -> Result<(), String>;
    fn square_monster(&mut self, chunk: &Self::Chunk, grid: Loc) -> Option<Self::Monster>;
}

/// Port of `test-utils.c:t_add_monster:111-118`. The returned monster is
/// mandatory, as with the C assertion; a missing result is a harness failure.
pub fn t_add_monster<B: MonsterBackend>(
    backend: &mut B,
    chunk: &mut B::Chunk,
    grid: Loc,
    race: &str,
) -> Result<B::Monster, String> {
    let race = backend
        .lookup_monster(race)
        .ok_or_else(|| format!("test monster race {race:?} was not found"))?;
    let group_info = MonsterGroupInfo {
        index: 0,
        role: MonsterGroupRole::MON_GROUP_LEADER,
    };
    backend.place_new_monster(chunk, grid, race, false, false, group_info, ORIGIN_DROP)?;
    backend
        .square_monster(chunk, grid)
        .ok_or_else(|| "placed test monster is absent from its grid".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Backend {
        paths: Option<FilePaths>,
        calls: Vec<&'static str>,
    }

    impl TestBackend for Backend {
        fn init_file_paths(&mut self, paths: &FilePaths) -> Result<(), String> {
            self.paths = Some(paths.clone());
            self.calls.push("paths");
            Ok(())
        }

        fn init_game_constants(&mut self) -> Result<(), String> {
            self.calls.push("constants");
            Ok(())
        }

        fn init_arrays(&mut self) -> Result<(), String> {
            self.calls.push("arrays");
            Ok(())
        }
    }

    #[test]
    fn paths_keep_the_c_buffer_limit_and_sound_stubs_succeed() {
        let long = "a".repeat(600);
        let paths = FilePaths::new(&long, "lib", "data").terminated();
        assert_eq!(paths.config.len(), 511);
        assert_eq!(paths.lib, "lib/");
        assert_eq!(paths.data, "data/");
        let mut hooks = ();
        assert_eq!(init_sound_sdl(&mut hooks, 0, &[]), 0);
        assert_eq!(init_sound_win(&mut hooks, 0, &[]), 0);
    }

    #[test]
    fn test_default_and_force_path_match_the_c_selection() {
        let defaults = FilePaths::new("config", "lib/", "data");
        let mut backend = Backend::default();
        read_edit_files(&mut backend, &defaults, Some("test-lib"), false).unwrap();
        assert_eq!(
            backend.paths.unwrap(),
            FilePaths::new("test-lib/", "test-lib/", "test-lib/")
        );
        assert_eq!(backend.calls, ["paths", "constants", "arrays"]);

        let mut backend = Backend::default();
        set_file_paths(&mut backend, &defaults, Some("test-lib"), true).unwrap();
        assert_eq!(
            backend.paths.unwrap(),
            FilePaths::new("config/", "lib/", "data/")
        );
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Grid {
        height: i32,
        width: i32,
        features: Vec<i32>,
    }

    #[derive(Default)]
    struct Arena {
        calls: Vec<(i32, i32)>,
        placement: Option<Placement>,
        produce_monster: bool,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Placement {
        race: String,
        grid: Loc,
        as_unique: bool,
        allow_group: bool,
        group_info: MonsterGroupInfo,
        origin: i32,
    }

    impl ArenaBackend for Arena {
        type Chunk = Grid;

        fn default_dimensions(&self) -> (i32, i32) {
            (3, 4)
        }

        fn cave_new(&mut self, height: i32, width: i32) -> Result<Grid, String> {
            Ok(Grid {
                height,
                width,
                features: vec![FEAT_FLOOR; (height * width) as usize],
            })
        }

        fn square_set_feat(
            &mut self,
            chunk: &mut Grid,
            grid: Loc,
            feature: i32,
        ) -> Result<(), String> {
            chunk.features[(grid.y * chunk.width + grid.x) as usize] = feature;
            self.calls.push((grid.x, grid.y));
            Ok(())
        }
    }

    impl MonsterBackend for Arena {
        type Race = String;
        type Monster = Placement;

        fn lookup_monster(&mut self, race: &str) -> Option<String> {
            (race == "Human").then(|| race.to_owned())
        }

        fn place_new_monster(
            &mut self,
            _chunk: &mut Grid,
            grid: Loc,
            race: String,
            as_unique: bool,
            allow_group: bool,
            group_info: MonsterGroupInfo,
            origin: i32,
        ) -> Result<(), String> {
            if self.produce_monster {
                self.placement = Some(Placement {
                    race,
                    grid,
                    as_unique,
                    allow_group,
                    group_info,
                    origin,
                });
            }
            Ok(())
        }

        fn square_monster(&mut self, _chunk: &Grid, grid: Loc) -> Option<Placement> {
            self.placement
                .clone()
                .filter(|placement| placement.grid == grid)
        }
    }

    #[test]
    fn monster_utility_preserves_all_c_arguments_and_returns_the_monster() {
        let mut backend = Arena::default();
        let mut chunk = t_build_arena(&mut backend, 2, 2).unwrap();
        backend.produce_monster = true;
        let grid = Loc { x: 1, y: 0 };
        let placed = t_add_monster(&mut backend, &mut chunk, grid, "Human").unwrap();
        assert_eq!(placed.race, "Human");
        assert_eq!(placed.grid, grid);
        assert!(!placed.as_unique && !placed.allow_group);
        assert_eq!(placed.group_info.index, 0);
        assert_eq!(placed.group_info.role, MonsterGroupRole::MON_GROUP_LEADER);
        assert_eq!(placed.origin, ORIGIN_DROP);
        assert!(t_add_monster(&mut backend, &mut chunk, grid, "missing").is_err());
        backend.produce_monster = false;
        backend.placement = None;
        assert!(t_add_monster(&mut backend, &mut chunk, grid, "Human").is_err());
    }

    #[test]
    fn arena_uses_defaults_and_builds_a_permanent_perimeter() {
        let mut backend = Arena::default();
        let grid = t_build_arena(&mut backend, 0, 0).unwrap();
        assert_eq!((grid.height, grid.width), (3, 4));
        assert_eq!(
            backend.calls.len(),
            (grid.height * grid.width + 2 * grid.height + 2 * grid.width) as usize
        );
        for y in 0..grid.height {
            for x in 0..grid.width {
                let expected = if x == 0 || y == 0 || x == grid.width - 1 || y == grid.height - 1 {
                    FEAT_PERM
                } else {
                    FEAT_FLOOR
                };
                assert_eq!(grid.features[(y * grid.width + x) as usize], expected);
            }
        }
    }
}
