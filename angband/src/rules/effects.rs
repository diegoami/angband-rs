#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

use super::project::proj_name_to_idx;
use super::target::target_get_monster;
use crate::base::dice::{dice_random_value_with, dice_roll, Dice};
use crate::base::rand::damroll;
use crate::base::util::my_stricmp;
use crate::cave::cave_monster;
use crate::data::init::EFFECT_NAMES;
use crate::list::effects::{EF_MAX, EF_NONE, EF_RANDOM, EF_SELECT};
use crate::mon::summon::summon_name_to_idx;
use crate::mon::timed::mon_timed_name_to_idx;
use crate::mon::types::Summon;
use crate::mon::util::ShapeRelocation;
use crate::obj::gear::equipped_item_by_slot_name;
use crate::obj::source::EffectSource;
use crate::obj::types::{DiceId, Effect, ObjectLocation};
use crate::player::stat_name_to_idx;
use crate::player::timed::{timed_name_to_idx, PlayerTimedContext};
use crate::player::types::PlayerShape;
use crate::player::util::shape_name_to_idx;
use crate::types::misc::{EffectId, Loc, MonsterRaceId, ObjectRef, RandomValue};
use crate::types::state::{EventBus, GameData, Messages, Ui};
use crate::types::target::Target;
use std::ffi::CStr;

/// The effects and dice that belong to one table of loaded records.
#[derive(Default)]
pub struct EffectStore {
    effects: Vec<Option<Effect>>,
    dice: Vec<Option<Dice>>,
}

/// Live game and frontend services available when an effect runs.
pub struct EffectRuntime<'a, 'game> {
    pub paths: &'a crate::types::state::Paths,
    pub context: &'a mut PlayerTimedContext<'game>,
    pub messages: &'a mut Messages,
    pub target: &'a mut crate::types::target::Target,
    pub ui: &'a mut dyn Ui,
    pub log: &'a mut dyn crate::types::state::Log,
    pub timed_hooks: &'a mut dyn crate::player::timed::PlayerTimedHooks,
    pub panel_contains: &'a dyn Fn(Loc) -> bool,
    pub relocate: &'a mut ShapeRelocation<'a>,
}

/// The table to consult for each effect and its dice.
pub enum EffectChainSource<'a> {
    /// A table owned by game data, borrowed briefly between handler calls.
    Loaded(fn(&GameData) -> &EffectStore),
    /// A temporary chain constructed outside the loaded game data.
    Standalone(&'a EffectStore),
}

/// Inputs shared by the effects in one invocation of a chain.
pub struct EffectInvocation<'a> {
    pub origin: EffectSource<'a>,
    pub object: Option<ObjectLocation<'a>>,
    pub aware: bool,
    pub direction: i32,
    pub beam: i32,
    pub boost: i32,
}

/// The data used to resolve effect subtype names while reading a file.
pub struct EffectLookupContext<'a> {
    pub shapes: &'a [PlayerShape],
    pub summons: &'a [Summon],
    pub messages: &'a mut Messages,
    pub event_bus: &'a mut EventBus,
}

impl EffectStore {
    pub fn insert_effect(&mut self, effect: Effect) -> Option<EffectId> {
        let id = EffectId(u16::try_from(self.effects.len()).ok()?);
        self.effects.push(Some(effect));
        Some(id)
    }

    pub fn effect(&self, id: EffectId) -> Option<&Effect> {
        self.effects.get(usize::from(id.0))?.as_ref()
    }

    pub fn effect_mut(&mut self, id: EffectId) -> Option<&mut Effect> {
        self.effects.get_mut(usize::from(id.0))?.as_mut()
    }

    pub fn insert_dice(&mut self, dice: Dice) -> DiceId {
        let id = DiceId(self.dice.len());
        self.dice.push(Some(dice));
        id
    }

    pub fn dice(&self, id: DiceId) -> Option<&Dice> {
        self.dice.get(id.0)?.as_ref()
    }

    pub fn dice_mut(&mut self, id: DiceId) -> Option<&mut Dice> {
        self.dice.get_mut(id.0)?.as_mut()
    }
}

fn skip_effects(store: &EffectStore, mut next: Option<EffectId>, count: i32) -> Option<EffectId> {
    for _ in 0..count {
        next = store.effect(next?)?.next;
    }
    next
}

/// Sequence an effect chain, retaining the previous dice value at nodes with no dice.
/// A malformed chain returns `None`. A cancelled selection returns `Some(false)`.
/// The order of rolls and alternative selection follows `src/effects.c:effect_do:381-515`.
pub(crate) fn execute_effect_sequence(
    context: &mut PlayerTimedContext<'_>,
    chain: EffectChainSource<'_>,
    first: Option<EffectId>,
    player_source: bool,
    identified: &mut bool,
    mut select: impl FnMut(&EffectStore, Option<EffectId>, i32) -> i32,
    mut apply: impl FnMut(&mut PlayerTimedContext<'_>, &Effect, RandomValue, &mut bool) -> bool,
) -> Option<bool> {
    let mut next = Some(first?);
    let mut value = RandomValue::default();
    let mut completed = false;
    while let Some(id) = next {
        let store = match &chain {
            EffectChainSource::Loaded(table) => table(context.data),
            EffectChainSource::Standalone(store) => store,
        };
        let mut effect = store
            .effect(id)
            .filter(|effect| effect_valid(Some(effect)))?;
        let mut choice_count = 0;
        if let Some(dice) = effect.dice {
            choice_count = dice_roll(context.rng, store.dice(dice)?, Some(&mut value));
        }
        let mut remaining = 1;
        let index = i32::from(effect.index);
        if matches!(index, EF_RANDOM | EF_SELECT) {
            if choice_count <= 0 {
                completed = true;
                next = effect.next;
                continue;
            }
            let choice = if index == EF_RANDOM || !player_source || choice_count < 2 {
                context.rng.randint0(choice_count)
            } else {
                *identified = true;
                match select(store, effect.next, choice_count) {
                    -1 => return Some(false),
                    -2 => context.rng.randint0(choice_count),
                    selected if (0..choice_count).contains(&selected) => selected,
                    _ => return None,
                }
            };
            remaining = choice_count - choice;
            let Some(chosen) = skip_effects(store, effect.next, choice) else {
                return Some(true);
            };
            effect = store
                .effect(chosen)
                .filter(|effect| effect_valid(Some(effect)))?;
            if let Some(dice) = effect.dice {
                dice_roll(context.rng, store.dice(dice)?, Some(&mut value));
            }
        }
        next = skip_effects(store, effect.next, remaining - 1);
        let effect = effect.clone();
        completed |= apply(context, &effect, value, identified);
    }
    Some(completed)
}

/// Port of `src/effects.c:free_effect:68-80`.
pub fn free_effect(source: Option<EffectId>, store: &mut EffectStore) {
    let mut next = source;
    while let Some(id) = next {
        let effect = store.effects[usize::from(id.0)]
            .take()
            .expect("effect chain link");
        next = effect.next;
        if let Some(dice) = effect.dice {
            drop(store.dice[dice.0].take());
        }
    }
}

/// Port of `src/effects.c:effect_subtype:137-277`.
pub fn effect_subtype(
    index: i32,
    r#type: Option<&CStr>,
    context: &mut EffectLookupContext<'_>,
) -> i32 {
    use crate::list::effects::*;
    use crate::types::trap::{GLYPH_DECOY, GLYPH_WARDING};

    let Some(subtype) = r#type else {
        return -1;
    };
    let bytes = subtype.to_bytes();
    let space = |&byte: &u8| matches!(byte, b' ' | b'\t'..=b'\r');
    let leading = bytes.iter().take_while(|byte| space(byte)).count();
    let number = &bytes[leading..];
    let sign = usize::from(matches!(number.first(), Some(b'+' | b'-')));
    let digits = number[sign..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digits > 0 {
        let end = sign + digits;
        if !number[end..].iter().all(space) {
            return -1;
        }
        return std::str::from_utf8(&number[..end])
            .expect("the sign and digits are ASCII")
            .parse::<i32>()
            .ok()
            .filter(|value| *value != i32::MIN && *value != i32::MAX)
            .unwrap_or(-1);
    }

    match index {
        EF_PROJECT_LOS | EF_PROJECT_LOS_AWARE | EF_DESTRUCTION | EF_SPOT | EF_SPHERE | EF_BALL
        | EF_BREATH | EF_ARC | EF_SHORT_BEAM | EF_LASH | EF_SWARM | EF_STRIKE | EF_STAR
        | EF_STAR_BALL | EF_BOLT | EF_BEAM | EF_BOLT_OR_BEAM | EF_LINE | EF_ALTER
        | EF_BOLT_STATUS | EF_BOLT_STATUS_DAM | EF_BOLT_AWARE | EF_MELEE_BLOWS | EF_TOUCH
        | EF_TOUCH_AWARE => proj_name_to_idx(Some(subtype)),
        EF_CURE | EF_TIMED_SET | EF_TIMED_INC | EF_TIMED_INC_NO_RES | EF_TIMED_DEC => {
            timed_name_to_idx(Some(subtype))
        }
        EF_NOURISH => match bytes {
            b"INC_BY" => 0,
            b"DEC_BY" => 1,
            b"SET_TO" => 2,
            b"INC_TO" => 3,
            _ => -1,
        },
        EF_MON_TIMED_INC => mon_timed_name_to_idx(Some(subtype)),
        EF_SUMMON => summon_name_to_idx(context.summons, Some(subtype)),
        EF_RESTORE_STAT | EF_DRAIN_STAT | EF_LOSE_RANDOM_STAT | EF_GAIN_STAT => {
            stat_name_to_idx(Some(subtype))
        }
        // ENCH_TO* values from src/effect-handler.h:28-31.
        EF_ENCHANT => match bytes {
            b"TOBOTH" => 0x03,
            b"TOHIT" => 0x01,
            b"TODAM" => 0x02,
            b"TOAC" => 0x04,
            _ => -1,
        },
        EF_SHAPECHANGE => shape_name_to_idx(
            context.shapes,
            context.messages,
            context.event_bus,
            Some(subtype),
        ),
        EF_EARTHQUAKE => match bytes {
            b"TARGETED" => 1,
            b"NONE" => 0,
            _ => -1,
        },
        EF_GLYPH => match bytes {
            b"WARDING" => GLYPH_WARDING,
            b"DECOY" => GLYPH_DECOY,
            _ => -1,
        },
        EF_TELEPORT if bytes == b"AWAY" => 1,
        EF_TELEPORT_TO if bytes == b"SELF" => 1,
        EF_TELEPORT | EF_TELEPORT_TO => -1,
        _ if bytes == b"NONE" => 0,
        _ => -1,
    }
}

/// Port of `src/effects.c:effect_value_base_by_name:330-356`.
pub fn effect_value_base_by_name(name: Option<&CStr>) -> Option<&'static CStr> {
    const NAMES: [&CStr; 7] = [
        c"SPELL_POWER",
        c"PLAYER_LEVEL",
        c"DUNGEON_LEVEL",
        c"MAX_SIGHT",
        c"WEAPON_DAMAGE",
        c"PLAYER_HP",
        c"MONSTER_PERCENT_HP_GONE",
    ];
    let name = name?;
    NAMES
        .into_iter()
        .find(|candidate| my_stricmp(name, candidate) == 0)
}

/// Evaluate a named dice base against the current game and optional reference race.
/// Port of the seven base callbacks in `src/effects.c:279-328`.
pub(crate) fn live_effect_value_base(
    context: &mut PlayerTimedContext<'_>,
    target: &Target,
    reference_race: Option<MonsterRaceId>,
    name: &CStr,
) -> Option<i32> {
    let cave = context.state.cave.and_then(|id| context.state.chunk(id));
    let value = match effect_value_base_by_name(Some(name))?.to_bytes() {
        // src/effects.c:effect_value_base_spell_power:279-291.
        b"SPELL_POWER" => {
            let race = reference_race.or_else(|| {
                let chunk = cave?;
                cave_monster(chunk, chunk.mon_current)?.race
            });
            race.and_then(|id| context.data.monsters.records.get(id.0 as usize))
                .map_or(0, |race| race.spell_power)
        }
        // src/effects.c:effect_value_base_player_level:293-296.
        b"PLAYER_LEVEL" => i32::from(context.player.lev),
        // src/effects.c:effect_value_base_dungeon_level:298-301.
        b"DUNGEON_LEVEL" => cave?.depth,
        // src/effects.c:effect_value_base_max_sight:303-306.
        b"MAX_SIGHT" => i32::from(context.data.constants.max_sight),
        // src/effects.c:effect_value_base_weapon_damage:308-315.
        b"WEAPON_DAMAGE" => {
            let weapon =
                equipped_item_by_slot_name(&context.data.bodies.slots, context.player, c"weapon")
                    .and_then(|id| context.player.gear_object(id));
            weapon.map_or(0, |object| {
                damroll(context.rng, i32::from(object.dd), i32::from(object.ds))
                    + i32::from(object.to_d)
            })
        }
        // src/effects.c:effect_value_base_player_hp:317-320.
        b"PLAYER_HP" => i32::from(context.player.chp),
        // src/effects.c:effect_value_base_monster_percent_hp_gone:322-328.
        b"MONSTER_PERCENT_HP_GONE" => cave
            .and_then(|chunk| target_get_monster(chunk, target))
            .map_or(0, |monster| {
                let maximum = i32::from(monster.maxhp);
                (maximum - i32::from(monster.hp)) * 100 / maximum
            }),
        _ => return None,
    };
    Some(value)
}

#[test]
fn live_effect_value_bases_match_the_pinned_c_callbacks() {
    use crate::cave::cave_new;
    use crate::mon::types::{Monster, MonsterRace};
    use crate::obj::types::Object;
    use crate::player::types::{EquipSlot, EquipSlotId, Player, PlayerBody};
    use crate::types::misc::ObjectId;
    use crate::types::state::{CommandQueue, GameState, Rng};
    use std::ffi::CString;

    let mut cases = include_str!("../../../parity/tests/fixtures/live-effect-bases.tsv").lines();
    assert_eq!(
        cases.next(),
        Some("case\tname\tweapon\tcurrent\treference\ttargeted\tfound\tvalue\trng\tnext")
    );
    let mut case_count = 0;
    for row in cases {
        let fields = row.split('\t').collect::<Vec<_>>();
        let [scenario, name, weapon, current, reference, targeted, found, value, rng_state, next] =
            fields.as_slice()
        else {
            panic!("invalid live dice-base row {row}");
        };

        let mut data = GameData::default();
        data.constants.max_sight = 19;
        data.constants.level_monster_max = 3;
        data.monsters.records.extend([
            MonsterRace::default(),
            MonsterRace {
                ridx: 1,
                spell_power: 37,
                ..MonsterRace::default()
            },
            MonsterRace {
                ridx: 2,
                spell_power: 89,
                ..MonsterRace::default()
            },
        ]);
        data.bodies.slots.push(EquipSlot {
            name: Some(c"weapon".to_owned()),
            obj: (*weapon == "1").then_some(ObjectId(0)),
            ..EquipSlot::default()
        });
        let mut player = Player {
            lev: 27,
            depth: 6,
            chp: 31,
            body: PlayerBody {
                count: 1,
                slots: Some(EquipSlotId(0)),
                ..PlayerBody::default()
            },
            gear_slots: vec![Some(Object {
                dd: 2,
                ds: 5,
                to_d: 3,
                ..Object::default()
            })],
            ..Player::default()
        };
        let mut state = GameState::default();
        let id = cave_new(&data, &mut state, 5, 5).expect("live test cave");
        state.cave = Some(id);
        let cave = state.chunk_mut(id).expect("owned test cave");
        cave.depth = 18;
        cave.mon_current = i32::from(*current == "1");
        cave.monsters[1] = Some(Monster {
            midx: 1,
            race: Some(MonsterRaceId(1)),
            hp: 13,
            maxhp: 31,
            ..Monster::default()
        });
        let target = Target {
            midx: i32::from(*targeted == "1"),
            ..Target::default()
        };
        let mut rng = Rng::default();
        rng.rand_quick = true;
        rng.rand_value = 386719;
        let mut context = PlayerTimedContext {
            data: &mut data,
            player: &mut player,
            state: &mut state,
            rng: &mut rng,
            commands: &mut CommandQueue::default(),
            events: &mut EventBus::default(),
        };
        let name = CString::new(*name).expect("a fixture base name");
        let expected = (*found == "1").then(|| value.parse::<i32>().unwrap());
        assert_eq!(
            live_effect_value_base(
                &mut context,
                &target,
                (*reference == "1").then_some(MonsterRaceId(2)),
                &name,
            ),
            expected,
            "{scenario}"
        );
        assert_eq!(
            context.rng.rand_value,
            rng_state.parse::<u32>().unwrap(),
            "{scenario}"
        );
        assert_eq!(
            context.rng.randint0(100_000),
            next.parse::<i32>().unwrap(),
            "{scenario}"
        );
        case_count += 1;
    }
    assert_eq!(case_count, 13);
}

#[test]
fn shared_effect_subtype_uses_pinned_lookup_and_number_rules() {
    use crate::list::effects::*;
    use crate::list::elements::ELEM_COLD;
    use crate::list::mon_timed::MON_TMD_SLEEP;
    use crate::list::player_timed::TMD_POISONED;
    use crate::list::stats::STAT_STR;

    let shapes = [PlayerShape {
        name: Some(c"WOLF".to_owned()),
        sidx: 7,
        ..PlayerShape::default()
    }];
    let summons = [Summon {
        name: Some(c"KIN".to_owned()),
        ..Summon::default()
    }];
    let mut context = EffectLookupContext {
        shapes: &shapes,
        summons: &summons,
        messages: &mut Messages::default(),
        event_bus: &mut EventBus::default(),
    };
    for (effect, subtype, expected) in [
        (EF_BALL, c"cold", ELEM_COLD),
        (EF_CURE, c"poisoned", TMD_POISONED),
        (EF_MON_TIMED_INC, c"SLEEP", MON_TMD_SLEEP),
        (EF_MON_TIMED_INC, c"sleep", -1),
        (EF_SUMMON, c"KIN", 0),
        (EF_SUMMON, c"kin", -1),
        (EF_GAIN_STAT, c"str", STAT_STR),
        (EF_SHAPECHANGE, c"WOLF", 7),
        (EF_SHAPECHANGE, c"wolf", -1),
        (EF_NOURISH, c"INC_TO", 3),
        (EF_ENCHANT, c"TOBOTH", 3),
        (EF_TELEPORT, c"AWAY", 1),
        (EF_TELEPORT, c"NONE", -1),
        (EF_TELEPORT_TO, c"SELF", 1),
        (EF_DAMAGE, c"NONE", 0),
        (EF_DAMAGE, c"\x0b-2 \t", -2),
        (EF_DAMAGE, c"+14", 14),
        (EF_DAMAGE, c"2x", -1),
        (EF_DAMAGE, c"2147483647", -1),
        (EF_DAMAGE, c"-2147483648", -1),
    ] {
        assert_eq!(
            effect_subtype(effect, Some(subtype), &mut context),
            expected,
            "{effect}: {subtype:?}"
        );
    }
    assert_eq!(
        effect_value_base_by_name(Some(c"player_hp")),
        Some(c"PLAYER_HP")
    );
    assert_eq!(effect_value_base_by_name(Some(c"PLAYER_HP_X")), None);
}

#[test]
fn shared_effect_cleanup_releases_only_the_selected_chain() {
    let mut store = EffectStore::default();
    let first_dice = store.insert_dice(Dice::default());
    let second_dice = store.insert_dice(Dice::default());
    let tail = store
        .insert_effect(Effect {
            dice: Some(second_dice),
            ..Effect::default()
        })
        .unwrap();
    let head = store
        .insert_effect(Effect {
            dice: Some(first_dice),
            ..Effect::default()
        })
        .unwrap();
    store.effect_mut(head).unwrap().next = Some(tail);
    let outside_dice = store.insert_dice(Dice::default());
    store.dice_mut(outside_dice).unwrap().b = 12;
    let outside = store
        .insert_effect(Effect {
            dice: Some(outside_dice),
            ..Effect::default()
        })
        .unwrap();

    free_effect(Some(head), &mut store);
    assert!(store.effect(head).is_none());
    assert!(store.effect(tail).is_none());
    assert!(store.dice(first_dice).is_none());
    assert!(store.dice(second_dice).is_none());
    assert_eq!(store.effect(outside).unwrap().dice, Some(outside_dice));
    assert_eq!(store.dice(outside_dice).unwrap().b, 12);
}

/// Resolve an effect name to the ID used by loaded effect records.
/// Port of `src/effects.c:effect_lookup:119-132`.
pub fn effect_lookup(name: Option<&CStr>) -> i32 {
    let Some(name) = name else {
        return EF_MAX;
    };
    (1..EF_MAX)
        .find(|&index| EFFECT_NAMES[index as usize] == name)
        .unwrap_or(EF_MAX)
}

#[test]
fn effect_lookup_matches_runtime_names_and_missing_values() {
    use crate::list::effects::EF_TIMED_INC;

    assert_eq!(effect_lookup(Some(c"TIMED_INC")), EF_TIMED_INC);
    assert_eq!(effect_lookup(Some(c"timed_inc")), EF_MAX);
    assert_eq!(effect_lookup(Some(c"NONE")), EF_MAX);
    assert_eq!(effect_lookup(None), EF_MAX);
}

/// Argument layout for the description template in the shared effect list.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EffectFormat {
    EFINFO_NONE,
    EFINFO_DICE,
    EFINFO_HEAL,
    EFINFO_CONST,
    EFINFO_FOOD,
    EFINFO_CURE,
    EFINFO_TIMED,
    EFINFO_STAT,
    EFINFO_SEEN,
    EFINFO_SUMM,
    EFINFO_TELE,
    EFINFO_QUAKE,
    EFINFO_BALL,
    EFINFO_SPOT,
    EFINFO_BREATH,
    EFINFO_SHORT,
    EFINFO_LASH,
    EFINFO_BOLT,
    EFINFO_BOLTD,
    EFINFO_TOUCH,
}

#[derive(Clone, Copy)]
pub(super) struct EffectDefinition {
    aimed: bool,
    pub format: EffectFormat,
    pub description: &'static CStr,
}

const EFFECT_DEFINITIONS: [EffectDefinition; EF_MAX as usize] = {
    let mut definitions = [EffectDefinition {
        aimed: false,
        format: EffectFormat::EFINFO_NONE,
        description: c"",
    }; EF_MAX as usize];
    let mut index = 1;
    macro_rules! define {
        ($name:ident, $aimed:literal, $info:tt, $args:literal, $format:ident, $description:literal, $menu:literal) => {{
            definitions[index] = EffectDefinition {
                aimed: $aimed,
                format: EffectFormat::$format,
                description: match CStr::from_bytes_with_nul(concat!($description, "\0").as_bytes())
                {
                    Ok(description) => description,
                    Err(_) => panic!("invalid effect description template"),
                },
            };
            index += 1;
        }};
    }
    crate::list_effects_entries!(define);
    assert!(index == definitions.len());
    definitions
};

pub(super) fn effect_definition(effect: &Effect) -> Option<&'static EffectDefinition> {
    effect_valid(Some(effect)).then(|| &EFFECT_DEFINITIONS[effect.index as usize])
}

/// Port of `src/effects.c:effect_valid:82-86`.
pub fn effect_valid(effect: Option<&crate::obj::types::Effect>) -> bool {
    effect.is_some_and(|effect| (EF_NONE + 1..EF_MAX).contains(&i32::from(effect.index)))
}

/// Check whether any effect in a valid chain requires aiming.
/// Port of `src/effects.c:effect_aim:88-101`.
pub fn effect_aim(store: &EffectStore, effect: Option<EffectId>) -> bool {
    let mut current = effect.and_then(|id| store.effect(id));
    if !effect_valid(current) {
        return false;
    }
    while let Some(effect) = current {
        if effect_definition(effect).is_some_and(|definition| definition.aimed) {
            return true;
        }
        current = effect.next.and_then(|id| store.effect(id));
    }
    false
}

/// Borrow the description template for an effect.
/// Port of `src/effects.c:effect_desc:111-117`.
pub fn effect_desc(effect: Option<&Effect>) -> Option<&'static CStr> {
    Some(effect_definition(effect?)?.description)
}

fn effect_store_for<'a>(data: &'a GameData, chain: &'a EffectChainSource<'a>) -> &'a EffectStore {
    match chain {
        EffectChainSource::Loaded(select) => select(data),
        EffectChainSource::Standalone(store) => store,
    }
}

/// Execute an effect chain.
///
/// \param effect is the effect chain
/// \param origin is the origin of the effect (player, monster etc.)
/// \param obj    is the object making the effect happen (or NULL)
/// \param ident  will be updated if the effect is identifiable
/// (NB: no effect ever sets *ident to false)
/// \param aware  indicates whether the player is aware of the effect already
/// \param dir    is the direction the effect will go in
/// \param beam   is the base chance out of 100 that a BOLT_OR_BEAM effect will beam
/// \param boost  is the extent to which skill surpasses difficulty, used as % boost. It
/// ranges from 0 to 138.
/// \param cmd    If the effect is invoked as part of a command, this is the
/// the command structure - used primarily so repeating the
/// command can use the same information without prompting the
/// player again.  Use NULL for this if not invoked as part of
/// a command.
/// Port of `src/effects.c:effect_do:381-515`.
pub fn effect_do(
    runtime: &mut EffectRuntime<'_, '_>,
    chain: EffectChainSource<'_>,
    first: Option<EffectId>,
    invocation: &mut EffectInvocation<'_>,
    ident: &mut bool,
    mut command: Option<&mut crate::game::cmd::core::QueuedCommand>,
) -> bool {
    use crate::game::cmd::core::cmd_get_effect_from_list;
    const CMD_OK: i32 = 0;
    use crate::game::input::get_effect_from_list;
    use crate::game::message::msg;
    use crate::list::effects::{
        EF_BALL, EF_CLEAR_VALUE, EF_DAMAGE, EF_DESTRUCTION, EF_DETECT_ORE, EF_DISENCHANT,
        EF_DRAIN_LIGHT, EF_DRAIN_MANA, EF_DRAIN_STAT, EF_EARTHQUAKE, EF_GRANITE, EF_HEAL_HP,
        EF_PROJECT_LOS, EF_RANDOM, EF_RESTORE_STAT, EF_RUBBLE, EF_SELECT, EF_SET_VALUE, EF_SPOT,
        EF_SUMMON, EF_TELEPORT, EF_TELEPORT_LEVEL, EF_TELEPORT_TO, EF_TIMED_INC,
        EF_TIMED_INC_NO_RES, EF_WAKE,
    };
    use crate::player::calcs::PlayerDisplay;
    use crate::rules::handler_attack::{
        effect_handler_ball, effect_handler_damage, effect_handler_destruction,
        effect_handler_earthquake, effect_handler_heal_hp, effect_handler_project_los,
        effect_handler_spot,
    };
    use crate::rules::handler_general::{
        effect_handler_clear_value, effect_handler_detect_ore, effect_handler_disenchant,
        effect_handler_drain_light, effect_handler_drain_mana, effect_handler_drain_stat,
        effect_handler_granite, effect_handler_restore_stat, effect_handler_rubble,
        effect_handler_set_value, effect_handler_summon, effect_handler_teleport,
        effect_handler_teleport_level, effect_handler_teleport_to, effect_handler_timed_inc,
        effect_handler_timed_inc_no_res, effect_handler_wake,
    };
    use crate::types::misc::RandomValue;

    let mut completed = false;
    let mut value = RandomValue::default();
    let mut current = first;

    loop {
        let mut choice_count = 0;
        let mut leftover = 1;

        let (
            valid,
            mut index,
            mut dice,
            mut next,
            mut subtype,
            mut radius,
            mut other,
            mut y,
            mut x,
            mut text,
        ) = {
            let store = effect_store_for(runtime.context.data, &chain);
            let eff = current.and_then(|id| store.effect(id));
            if !effect_valid(eff) {
                (false, 0, None, None, 0, 0, 0, 0, 0, None)
            } else {
                let eff = eff.expect("validated effect");
                (
                    true,
                    i32::from(eff.index),
                    eff.dice,
                    eff.next,
                    eff.subtype,
                    eff.radius,
                    eff.other,
                    eff.y,
                    eff.x,
                    eff.msg.clone(),
                )
            }
        };

        if !valid {
            msg(
                runtime.messages,
                runtime.context.events,
                Some(c"Bad effect passed to effect_do().  Please report this bug."),
                &[],
            );
            return false;
        }

        if let Some(dice_id) = dice {
            let store = effect_store_for(runtime.context.data, &chain);
            if let Some(d) = store.dice(dice_id) {
                let d = d.clone();
                choice_count = roll_effect_dice(runtime, &d, &mut value);
            }
        }

        /* Deal with special random and select effects */
        if index == EF_RANDOM || index == EF_SELECT {
            let mut choice = 0;

            /*
             * If it has no subeffects, act as if it completed
             * successfully and go to the next effect.
             */
            if choice_count <= 0 {
                completed = true;
                current = next;
                if current.is_none() {
                    break;
                }
                continue;
            }

            /*
             * Treat select effects like random ones if they
             * aren't from a player or if there's really no choice
             * to be made.
             */
            if index == EF_RANDOM
                || !matches!(invocation.origin, EffectSource::Player)
                || choice_count < 2
            {
                choice = runtime.context.rng.randint0(choice_count);
            } else {
                /*
                 * Since a choice is presented, allow
                 * identification, even if no choice is made.
                 */
                *ident = true;
                if let Some(cmd) = command.as_deref_mut() {
                    if cmd_get_effect_from_list(
                        cmd,
                        runtime,
                        &chain,
                        c"list_index",
                        &mut choice,
                        None,
                        next,
                        choice_count,
                        true,
                    ) != CMD_OK
                    {
                        return false;
                    }
                } else {
                    let store = effect_store_for(runtime.context.data, &chain);
                    choice =
                        get_effect_from_list(runtime.ui, None, store, next, choice_count, true);
                    if choice == -1 {
                        return false;
                    }
                }

                /*
                 * If the player chose to use a random effect,
                 * roll for it.
                 */
                if choice == -2 {
                    choice = runtime.context.rng.randint0(choice_count);
                }
                assert!(choice >= 0 && choice < choice_count);
            }

            leftover = choice_count - choice;

            /* Skip to the chosen effect */
            current = next;
            let mut skip = choice;
            while skip > 0 {
                skip -= 1;
                let Some(id) = current else {
                    break;
                };
                let store = effect_store_for(runtime.context.data, &chain);
                current = store.effect(id).and_then(|e| e.next);
            }
            let Some(chosen_id) = current else {
                /*
                 * There's fewer subeffects than expected.  Act
                 * as if it ran successfully.
                 */
                completed = true;
                break;
            };

            {
                let store = effect_store_for(runtime.context.data, &chain);
                if let Some(eff) = store.effect(chosen_id) {
                    index = i32::from(eff.index);
                    dice = eff.dice;
                    next = eff.next;
                    subtype = eff.subtype;
                    radius = eff.radius;
                    other = eff.other;
                    y = eff.y;
                    x = eff.x;
                    text = eff.msg.clone();
                }
            }

            /* Roll the damage, if needed */
            if let Some(dice_id) = dice {
                let store = effect_store_for(runtime.context.data, &chain);
                if let Some(d) = store.dice(dice_id) {
                    let d = d.clone();
                    roll_effect_dice(runtime, &d, &mut value);
                }
            }
        }

        /* Handle the effect */
        let handled = match index {
            EF_DAMAGE => Some(effect_handler_damage(
                runtime,
                &invocation.origin,
                value,
                text.as_deref(),
                ident,
            )),
            EF_HEAL_HP => Some(effect_handler_heal_hp(
                runtime.context.player,
                runtime.context.rng,
                runtime.messages,
                runtime.context.events,
                value,
                ident,
            )),
            EF_RESTORE_STAT => {
                let map_visible = || true;
                let display = PlayerDisplay {
                    character_generated: true,
                    map_is_visible: &map_visible,
                };
                Some(effect_handler_restore_stat(
                    runtime.context,
                    runtime.messages,
                    &display,
                    subtype,
                    ident,
                ))
            }
            EF_DETECT_ORE => Some(effect_handler_detect_ore(
                runtime.context,
                runtime.messages,
                &invocation.origin,
                invocation.aware,
                x,
                y,
                ident,
            )),
            EF_WAKE => Some(effect_handler_wake(
                runtime.context,
                runtime.messages,
                runtime.log,
                &invocation.origin,
                runtime.panel_contains,
                runtime.relocate,
                ident,
            )),
            EF_TELEPORT => Some(effect_handler_teleport(
                runtime,
                &invocation.origin,
                value,
                Loc { x, y },
                subtype,
                ident,
            )),
            EF_DESTRUCTION => Some(effect_handler_destruction(runtime, radius, subtype, ident)),
            EF_EARTHQUAKE => Some(effect_handler_earthquake(
                runtime,
                &invocation.origin,
                radius,
                subtype,
                ident,
            )),
            EF_DRAIN_LIGHT => Some(effect_handler_drain_light(runtime, value, ident)),
            EF_DRAIN_MANA => Some(effect_handler_drain_mana(
                runtime,
                &invocation.origin,
                value,
                ident,
            )),
            EF_DRAIN_STAT => Some(effect_handler_drain_stat(runtime, value, subtype, ident)),
            EF_GRANITE => Some(effect_handler_granite(runtime, &invocation.origin)),
            EF_RUBBLE => Some(effect_handler_rubble(runtime, ident)),
            EF_TIMED_INC => Some(effect_handler_timed_inc(
                runtime,
                &invocation.origin,
                value,
                subtype,
                other,
                invocation.aware,
                ident,
            )),
            EF_TIMED_INC_NO_RES => Some(effect_handler_timed_inc_no_res(
                runtime,
                &invocation.origin,
                value,
                subtype,
                other,
                invocation.aware,
                ident,
            )),
            EF_BALL => Some(effect_handler_ball(
                runtime,
                &invocation.origin,
                value,
                invocation.boost,
                subtype,
                radius,
                other,
                invocation.direction,
                used_object(invocation.object.as_ref()),
                ident,
            )),
            EF_SPOT => Some(effect_handler_spot(
                runtime,
                &invocation.origin,
                value,
                subtype,
                radius,
                other,
                ident,
            )),
            EF_PROJECT_LOS => Some(effect_handler_project_los(
                runtime,
                &invocation.origin,
                value,
                invocation.boost,
                subtype,
                other,
                used_object(invocation.object.as_ref()),
                ident,
            )),
            EF_TELEPORT_TO => Some(effect_handler_teleport_to(
                runtime,
                &invocation.origin,
                subtype,
                y,
                x,
                ident,
            )),
            EF_TELEPORT_LEVEL => Some(effect_handler_teleport_level(
                runtime,
                &invocation.origin,
                ident,
            )),
            EF_DISENCHANT => Some(effect_handler_disenchant(runtime, ident)),
            EF_SUMMON => Some(effect_handler_summon(
                runtime,
                &invocation.origin,
                value,
                subtype,
                other,
                ident,
            )),
            EF_SET_VALUE => Some(effect_handler_set_value(
                runtime.context.rng,
                runtime.context.state,
                value,
            )),
            EF_CLEAR_VALUE => Some(effect_handler_clear_value(runtime.context.state)),
            // A chosen sub-effect that is itself a choice reaches its own handler,
            // which only reports success (`effect-handler-general.c:493-496, 3614-3617`).
            EF_RANDOM | EF_SELECT => Some(true),
            _ => None,
        };
        if let Some(ok) = handled {
            completed = ok || completed;
        }

        /* Get the next effect, if there is one */
        let mut advance = leftover;
        let mut cursor = current;
        while advance > 0 {
            advance -= 1;
            let Some(id) = cursor else {
                break;
            };
            cursor = if id == current.expect("current") && advance == leftover - 1 {
                next
            } else {
                let store = effect_store_for(runtime.context.data, &chain);
                store.effect(id).and_then(|e| e.next)
            };
        }
        current = cursor;
        if current.is_none() {
            break;
        }
    }

    completed
}

/// Roll an effect's dice, resolving its named bases against the live game.
/// Port of `src/z-dice.c:dice_roll:579-592`.
fn roll_effect_dice(
    runtime: &mut EffectRuntime<'_, '_>,
    dice: &Dice,
    value: &mut RandomValue,
) -> i32 {
    *value = dice_random_value_with(dice, |name| {
        live_effect_value_base(runtime.context, runtime.target, None, name)
            .expect("a known dice base")
    });
    let rolled = damroll(runtime.context.rng, value.dice, value.sides);
    value.base.wrapping_add(rolled)
}

/// The listed item an effect is used from, which its projection spares.
fn used_object(object: Option<&ObjectLocation<'_>>) -> Option<ObjectRef> {
    match object {
        Some(ObjectLocation::Listed(target)) => Some(*target),
        _ => None,
    }
}

/// Perform a single effect with a simple dice string and parameters
/// Calling with ident a valid pointer will (depending on effect) give success
/// information; ident = NULL will ignore this
/// Port of `src/effects.c:effect_simple:522-558`.
pub fn effect_simple(
    runtime: &mut EffectRuntime<'_, '_>,
    index: i32,
    origin: EffectSource<'_>,
    dice_string: Option<&CStr>,
    subtype: i32,
    radius: i32,
    other: i32,
    y: i32,
    x: i32,
    ident: Option<&mut bool>,
) {
    use crate::base::dice::{dice_new, dice_parse_string};
    use crate::game::input::get_aim_dir;
    use crate::types::cave::DIR_TARGET;

    let mut dir = DIR_TARGET;
    let mut dummy_ident = false;

    /* Set all the values */
    let mut dice = dice_new();
    dice_parse_string(Some(&mut dice), dice_string);
    let mut store = EffectStore::default();
    let dice_id = store.insert_dice(dice);
    let effect_id = store.insert_effect(Effect {
        index: index as u16,
        dice: Some(dice_id),
        subtype,
        radius,
        other,
        y,
        x,
        ..Effect::default()
    });

    /* Direction if needed */
    if effect_aim(&store, effect_id) {
        get_aim_dir(runtime.ui, Some(&mut dir));
    }

    /* Do the effect */
    let ident_ref = ident.unwrap_or(&mut dummy_ident);
    let mut invocation = EffectInvocation {
        origin,
        object: None,
        aware: true,
        direction: dir,
        beam: 0,
        boost: 0,
    };
    effect_do(
        runtime,
        EffectChainSource::Standalone(&store),
        effect_id,
        &mut invocation,
        ident_ref,
        None,
    );
}

// BEGIN GENERATED SIGNATURE STUBS

/// Port of `src/effects.c:effect_info:103-109`.
pub fn effect_info(effect: Option<&crate::obj::types::Effect>) -> Option<&std::ffi::CStr> {
    todo!()
}
/// Returns N which is the 1 in N chance for recharging to fail.
/// Port of `src/effects.c:recharge_failure_chance:563-569`.
pub fn recharge_failure_chance(obj: Option<&crate::obj::types::Object>, strength: i32) -> i32 {
    todo!()
}
// END GENERATED SIGNATURE STUBS
