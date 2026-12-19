#![allow(clippy::ptr_arg)]
#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::datafile::{parse_file_quit_not_found, FileParserContext};
use super::parser::{
    parser_destroy, parser_getint, parser_getstr, parser_getsym, parser_new, parser_priv,
    parser_reg, parser_setpriv, Parser, ParserError,
};
use crate::base::util::{Log, Quit};
use crate::list::{dun_profiles::DUN_COUNT, rooms::ROOM_COUNT};
use crate::types::misc::{
    AngbandConstants, CaveBuilder, CaveProfile, CaveProfileId, Errr, RoomBuilder, RoomProfile,
    RoomProfileId, StreamerProfile, TunnelProfile,
};
use std::ffi::CStr;

// src/generate.c:63-80.
const CAVE_BUILDERS: [CaveBuilder; DUN_COUNT] = {
    use CaveBuilder::*;
    [
        Town, Modified, Moria, Lair, Gauntlet, HardCentre, Labyrinth, Cavern, Classic,
    ]
};
const CAVE_NAMES: [&[u8]; DUN_COUNT] = {
    let mut names: [&[u8]; DUN_COUNT] = [&[]; DUN_COUNT];
    let mut index = 0;
    macro_rules! add_name {
        ($name:literal, $builder:ident) => {
            names[index] = $name.as_bytes();
            index += 1;
        };
    }
    crate::list_dun_profiles_entries!(add_name);
    assert!(index == DUN_COUNT);
    names
};

const ROOM_BUILDERS: [RoomBuilder; ROOM_COUNT] = {
    use RoomBuilder::*;
    [
        Staircase,
        Simple,
        Moria,
        Large,
        Crossed,
        Circular,
        Overlap,
        Template,
        Interesting,
        Pit,
        Nest,
        Huge,
        RoomOfChambers,
        LesserVault,
        MediumVault,
        GreaterVault,
        LesserNewVault,
        MediumNewVault,
        GreaterNewVault,
    ]
};
const ROOM_SPECS: [(&[u8], u8, u8); ROOM_COUNT] = {
    let mut specs: [(&[u8], u8, u8); ROOM_COUNT] = [(&[], 0, 0); ROOM_COUNT];
    let mut index = 0;
    macro_rules! add_spec {
        ($name:literal, $height:literal, $width:literal, $builder:ident) => {
            specs[index] = ($name.as_bytes(), $height, $width);
            index += 1;
        };
    }
    crate::list_rooms_entries!(add_spec);
    assert!(index == ROOM_COUNT);
    specs
};

pub(super) fn room_builder_spec(name: &CStr) -> Option<(RoomBuilder, u8, u8)> {
    ROOM_SPECS
        .iter()
        .enumerate()
        .find(|(_, (candidate, _, _))| *candidate == name.to_bytes())
        .map(|(index, &(_, height, width))| (ROOM_BUILDERS[index], height, width))
}

fn current(p: &mut Parser<Vec<CaveProfile>>) -> Option<&mut CaveProfile> {
    parser_priv(p)?.last_mut()
}

/// Parsing functions for dungeon_profile.txt
/// Port of `src/generate.c:parse_profile_name:94-110`.
pub fn parse_profile_name(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    let name = parser_getstr(p, log, c"name")?;
    let Some(index) = CAVE_NAMES
        .iter()
        .position(|candidate| *candidate == name.to_bytes())
    else {
        return Ok(ParserError::NoBuilderFound);
    };
    let name = name.to_owned();
    let profiles = parser_priv(p).expect("cave profile parser state");
    let next = profiles
        .len()
        .checked_sub(1)
        .map(|id| CaveProfileId(id as u16));
    profiles.push(CaveProfile {
        name: Some(name),
        builder: Some(CAVE_BUILDERS[index]),
        next,
        ..CaveProfile::default()
    });
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_profile_params:112-122`.
pub fn parse_profile_params(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let block_size = parser_getint(p, log, c"block")?;
    let dun_rooms = parser_getint(p, log, c"rooms")?;
    let dun_unusual = parser_getint(p, log, c"unusual")?;
    let max_rarity = parser_getint(p, log, c"rarity")?;
    let profile = current(p).unwrap();
    profile.block_size = block_size;
    profile.dun_rooms = dun_rooms;
    profile.dun_unusual = dun_unusual;
    profile.max_rarity = max_rarity;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_profile_tunnel:124-135`.
pub fn parse_profile_tunnel(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let tun = TunnelProfile {
        rnd: parser_getint(p, log, c"rnd")?,
        chg: parser_getint(p, log, c"chg")?,
        con: parser_getint(p, log, c"con")?,
        pen: parser_getint(p, log, c"pen")?,
        jct: parser_getint(p, log, c"jct")?,
        ..TunnelProfile::default()
    };
    current(p).unwrap().tun = tun;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_profile_streamer:137-149`.
pub fn parse_profile_streamer(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let str = StreamerProfile {
        den: parser_getint(p, log, c"den")?,
        rng: parser_getint(p, log, c"rng")?,
        mag: parser_getint(p, log, c"mag")?,
        mc: parser_getint(p, log, c"mc")?,
        qua: parser_getint(p, log, c"qua")?,
        qc: parser_getint(p, log, c"qc")?,
        ..StreamerProfile::default()
    };
    current(p).unwrap().str = str;
    Ok(ParserError::None)
}
// Append before selecting the next room slot (src/generate.c:160-170).
fn append_room(profile: &mut CaveProfile, room: RoomProfile) {
    let index = profile.room_profiles.len();
    if let Some(previous) = profile.room_profiles.last_mut() {
        previous.next = Some(RoomProfileId(index));
    }
    profile.room_profiles.push(room);
}

/// Port of `src/generate.c:parse_profile_room:151-187`.
pub fn parse_profile_room(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    // The pinned C reads the current profile's room link before its null check.
    current(p).expect("profile header before a room record");
    let name = parser_getsym(p, log, c"name")?.to_owned();
    let Some((builder, _, _)) = room_builder_spec(&name) else {
        append_room(
            current(p).unwrap(),
            RoomProfile {
                name: Some(name),
                ..RoomProfile::default()
            },
        );
        return Ok(ParserError::NoRoomFound);
    };
    let room = RoomProfile {
        name: Some(name),
        builder: Some(builder),
        rating: parser_getint(p, log, c"rating")?,
        height: parser_getint(p, log, c"height")?,
        width: parser_getint(p, log, c"width")?,
        level: parser_getint(p, log, c"level")?,
        pit: parser_getint(p, log, c"pit")? == 1,
        rarity: parser_getint(p, log, c"rarity")?,
        cutoff: parser_getint(p, log, c"cutoff")?,
        next: None,
    };
    append_room(current(p).unwrap(), room);
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_profile_min_level:189-196`.
pub fn parse_profile_min_level(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let min_level = parser_getint(p, log, c"min")?;
    current(p).unwrap().min_level = min_level;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:parse_profile_alloc:198-205`.
pub fn parse_profile_alloc(
    p: &mut Parser<Vec<CaveProfile>>,
    log: &mut dyn Log,
) -> Result<ParserError, Quit> {
    if current(p).is_none() {
        return Ok(ParserError::MissingRecordHeader);
    }
    let alloc = parser_getint(p, log, c"alloc")?;
    current(p).unwrap().alloc = alloc;
    Ok(ParserError::None)
}
/// Port of `src/generate.c:init_parse_profile:207-218`.
pub fn init_parse_profile() -> Option<Parser<Vec<CaveProfile>>> {
    let mut p = parser_new();
    parser_setpriv(&mut p, Some(Vec::new()));
    parser_reg(&mut p, c"name str name", parse_profile_name);
    parser_reg(
        &mut p,
        c"params int block int rooms int unusual int rarity",
        parse_profile_params,
    );
    parser_reg(
        &mut p,
        c"tunnel int rnd int chg int con int pen int jct",
        parse_profile_tunnel,
    );
    parser_reg(
        &mut p,
        c"streamer int den int rng int mag int mc int qua int qc",
        parse_profile_streamer,
    );
    parser_reg(
        &mut p,
        c"room sym name int rating int height int width int level int pit int rarity int cutoff",
        parse_profile_room,
    );
    parser_reg(&mut p, c"min-level int min", parse_profile_min_level);
    parser_reg(&mut p, c"alloc int alloc", parse_profile_alloc);
    Some(p)
}
/// Port of `src/generate.c:run_parse_profile:220-222`.
pub fn run_parse_profile(
    p: &mut Parser<Vec<CaveProfile>>,
    context: &mut FileParserContext<'_>,
) -> Result<ParserError, Quit> {
    parse_file_quit_not_found(p, context, c"dungeon_profile")
}
/// Port of `src/generate.c:finish_parse_profile:224-293`.
pub fn finish_parse_profile(
    p: Parser<Vec<CaveProfile>>,
    constants: &mut AngbandConstants,
) -> Result<Vec<CaveProfile>, Errr> {
    let mut p = p;
    let mut profiles = std::mem::take(parser_priv(&mut p).expect("cave profile parser state"));
    constants.profile_max = profiles.len() as u16;
    let len = profiles.len();
    for (index, profile) in profiles.iter_mut().enumerate() {
        profile.next = (index + 1 < len).then_some(CaveProfileId((index + 1) as u16));
        profile.n_room_profiles = profile.room_profiles.len() as i32;
    }
    parser_destroy(p);
    Ok(profiles)
}
/// Port of `src/generate.c:cleanup_profile:295-305`.
pub fn cleanup_profile(data: &mut Vec<CaveProfile>) {
    *data = Vec::new();
}
