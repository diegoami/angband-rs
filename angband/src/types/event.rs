//! Game event types and payload (`game-event.h:27-220` at the pin).

use super::misc::{HostDataId, Loc, ObjectRef, Wchar};

/// `game_event_type`. The C names and declaration order are normative.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum GameEventType {
    EVENT_MAP = 0,
    EVENT_STATS,
    EVENT_HP,
    EVENT_MANA,
    EVENT_AC,
    EVENT_EXPERIENCE,
    EVENT_PLAYERLEVEL,
    EVENT_PLAYERTITLE,
    EVENT_GOLD,
    EVENT_MONSTERHEALTH,
    EVENT_DUNGEONLEVEL,
    EVENT_PLAYERSPEED,
    EVENT_RACE_CLASS,
    EVENT_STUDYSTATUS,
    EVENT_STATUS,
    EVENT_DETECTIONSTATUS,
    EVENT_FEELING,
    EVENT_LIGHT,
    EVENT_STATE,
    EVENT_PLAYERMOVED,
    EVENT_SEEFLOOR,
    EVENT_EXPLOSION,
    EVENT_BOLT,
    EVENT_MISSILE,
    EVENT_INVENTORY,
    EVENT_EQUIPMENT,
    EVENT_ITEMLIST,
    EVENT_MONSTERLIST,
    EVENT_MONSTERTARGET,
    EVENT_OBJECTTARGET,
    EVENT_MESSAGE,
    EVENT_SOUND,
    EVENT_BELL,
    EVENT_USE_STORE,
    EVENT_STORECHANGED,
    EVENT_INPUT_FLUSH,
    EVENT_MESSAGE_FLUSH,
    EVENT_CHECK_INTERRUPT,
    EVENT_REFRESH,
    EVENT_NEW_LEVEL_DISPLAY,
    EVENT_COMMAND_REPEAT,
    EVENT_ANIMATE,
    EVENT_CHEAT_DEATH,
    EVENT_INITSTATUS,
    EVENT_BIRTHPOINTS,
    EVENT_ENTER_INIT,
    EVENT_LEAVE_INIT,
    EVENT_ENTER_BIRTH,
    EVENT_LEAVE_BIRTH,
    EVENT_ENTER_GAME,
    EVENT_LEAVE_GAME,
    EVENT_ENTER_WORLD,
    EVENT_LEAVE_WORLD,
    EVENT_ENTER_STORE,
    EVENT_LEAVE_STORE,
    EVENT_ENTER_DEATH,
    EVENT_LEAVE_DEATH,
    EVENT_GEN_LEVEL_START,
    EVENT_GEN_LEVEL_END,
    EVENT_GEN_ROOM_START,
    EVENT_GEN_ROOM_CHOOSE_SIZE,
    EVENT_GEN_ROOM_CHOOSE_SUBTYPE,
    EVENT_GEN_ROOM_END,
    EVENT_GEN_TUNNEL_FINISHED,
    EVENT_HACK_MAP,
    EVENT_END,
}
pub use GameEventType::*;

pub const N_GAME_EVENTS: i32 = GameEventType::EVENT_END as i32 + 1;

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventMessage {
    pub msg: Option<String>,
    pub r#type: i32,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventBirthstage {
    pub reset: bool,
    pub hint: Option<String>,
    pub n_choices: i32,
    pub initial_choice: i32,
    pub choices: Vec<Option<String>>,
    pub helptexts: Vec<Option<String>>,
    pub xtra: Option<HostDataId>,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventBirthpoints {
    pub points: Vec<i32>,
    pub inc_points: Vec<i32>,
    pub remaining: i32,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventExplosion {
    pub proj_type: i32,
    pub num_grids: i32,
    pub distance_to_grid: Vec<i32>,
    pub drawing: bool,
    pub player_sees_grid: Vec<bool>,
    pub blast_grid: Vec<Loc>,
    pub centre: Loc,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventBolt {
    pub proj_type: i32,
    pub drawing: bool,
    pub seen: bool,
    pub beam: bool,
    pub oy: i32,
    pub ox: i32,
    pub y: i32,
    pub x: i32,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventMissile {
    /// `struct object *obj` of the missile: any container may hold it.
    pub obj: Option<ObjectRef>,
    pub seen: bool,
    pub y: i32,
    pub x: i32,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventSize {
    pub h: i32,
    pub w: i32,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventTunnel {
    pub nstep: i32,
    pub npierce: i32,
    pub ndug: i32,
    pub dstart: i32,
    pub dend: i32,
    pub early: bool,
}

/// Payload record of the C union (`game-event.h:113-211`), fields in C order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventHackMap {
    pub y: i32,
    pub x: i32,
    pub c: Wchar,
    pub a: u8,
}

/// Safe representation of the C `game_event_data` union (`game-event.h:113-211`).
/// `None` is the zero/no-payload case used by events without a dedicated variant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GameEventData {
    #[default]
    None,
    Point(Loc),
    String(Option<String>),
    Flag(bool),
    Message(EventMessage),
    Birthstage(EventBirthstage),
    Birthpoints(EventBirthpoints),
    Explosion(EventExplosion),
    Bolt(EventBolt),
    Missile(EventMissile),
    Size(EventSize),
    Tunnel(EventTunnel),
    HackMap(EventHackMap),
}

/// Safe dispatcher identity replaces `void (*game_event_handler)(...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventHandlerId(pub usize);
