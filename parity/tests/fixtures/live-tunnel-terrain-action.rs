use super::do_cmd_tunnel_aux;
use crate::base::bitflag::flag_has;
use crate::base::file::StdHost;
use crate::base::rand::{rand_state_init, Rng};
use crate::base::types::loc;
use crate::base::util::{Log, TextHooks};
use crate::cave::cave_new;
use crate::cave::map::cave_illuminate;
use crate::cave::square::{square, square_isglow, square_object, square_set_feat};
use crate::data::datafile::FileParserContext;
use crate::data::gamedata::{GameData, GameSeeds, GameState};
use crate::data::option::options_init_defaults;
use crate::game::message::{message_str, messages_init};
use crate::game::world::on_new_level;
use crate::list::object_modifiers::{
    OBJ_MOD_CON, OBJ_MOD_INT, OBJ_MOD_STR, OBJ_MOD_TUNNEL, OBJ_MOD_WIS,
};
use crate::list::player_flags::PF_COMBAT_REGEN;
use crate::list::terrain::{FEAT_FLOOR, FEAT_PERM};
use crate::list::tvals::{TV_DIGGING, TV_SWORD};
use crate::obj::gear::{equipped_item_by_slot_name, gear_insert_end, inven_carry, slot_by_name};
use crate::obj::knowledge::{object_learn_on_wield, object_set_base_known, object_touch};
use crate::obj::make::object_prep;
use crate::obj::types::{DetachedObject, Object, ObjectLocation};
use crate::player::birth::{player_init, player_make_simple, BirthContext};
use crate::player::calcs::PlayerDisplay;
use crate::player::path::find_path;
use crate::player::types::{ChunkId, Player, PF_SIZE};
use crate::player::util::player_place;
use crate::rules::store::store_reset;
use crate::types::misc::{Aspect, Loc, ObjectContainer, ObjectId, ObjectRef};
use crate::types::state::{CommandQueue, EventBus, Messages, Paths};
use crate::types::target::Target;
use std::ffi::CString;
use std::fmt::Write;
use std::path::Path;

const GRID: Loc = Loc { x: 4, y: 4 };

struct TestLog;
impl Log for TestLog {}

struct DiggingFixture {
    data: GameData,
    state: GameState,
    player: Player,
    rng: Rng,
    messages: Messages,
    commands: CommandQueue,
    events: EventBus,
}

impl DiggingFixture {
    fn new(paths: &Paths) -> Self {
        let (mut data, mut state) = GameData::load(paths, GameSeeds::default()).unwrap();
        let class = data
            .classes
            .records
            .iter()
            .find(|class| {
                !flag_has(&class.pflags, PF_SIZE, PF_COMBAT_REGEN)
                    && class.magic.spell_first == 1
                    && !class.magic.books.is_empty()
            })
            .and_then(|class| class.name.clone())
            .unwrap();
        let mut player = Player::default();
        options_init_defaults(
            &mut FileParserContext {
                user_dir: &paths.user,
                gamedata_dir: &paths.gamedata,
                text: &TextHooks::default(),
                host: &mut StdHost,
                log: &mut TestLog,
                error_limit: 0,
            },
            &mut player.opts,
        )
        .unwrap();
        let mut messages = std::mem::take(&mut state.messages);
        messages_init(&mut messages);
        let mut events = EventBus::default();
        player_init(&mut data, &mut state, &mut events, &mut player);
        let mut rng = Rng::default();
        rand_state_init(&mut rng, 23063);
        rng.rand_value = 23063;
        rng.rand_quick = true;
        let mut commands = CommandQueue::default();
        let mut context = BirthContext {
            data: &mut data,
            state: &mut state,
            player: &mut player,
            rng: &mut rng,
            messages: &mut messages,
            commands: &mut commands,
            events: &mut events,
        };
        player_make_simple(
            &mut context,
            paths,
            &mut TestLog,
            None,
            Some(&class),
            Some(c"Tester"),
            |ctx, log| {
                store_reset(
                    ctx.data,
                    ctx.state,
                    ctx.player,
                    ctx.rng,
                    ctx.messages,
                    ctx.events,
                    log,
                )
            },
        )
        .unwrap();
        Self {
            data,
            state,
            player,
            rng,
            messages,
            commands,
            events,
        }
    }

    fn item(&mut self, tval: i32) -> Option<DetachedObject> {
        let kind = self
            .data
            .object_kinds
            .records
            .iter()
            .find(|kind| kind.tval == tval && kind.sval == 1)
            .unwrap();
        let mut real = Object::default();
        object_prep(
            &self.data,
            &mut self.rng,
            &mut real,
            kind,
            0,
            Aspect::MINIMISE,
        );
        let mut known = Object::default();
        object_set_base_known(
            &self.data,
            self.player.obj_k.as_deref().unwrap(),
            &real,
            &mut known,
        );
        let mut object = Some(DetachedObject {
            real,
            known: Some(known),
        });
        object_touch(
            &mut self.data,
            &mut self.state,
            &mut self.rng,
            &mut self.messages,
            &mut self.events,
            &mut self.player,
            ObjectLocation::Detached(&mut object),
        );
        object
    }

    fn equip_tools(&mut self) -> (ObjectId, ObjectId) {
        let mut weapon = self.item(TV_SWORD);
        let attributes = &mut weapon.as_mut().unwrap().real;
        attributes.to_h = attributes.to_h.max(8);
        attributes.to_d = attributes.to_d.max(8);
        for (index, amount) in [
            (OBJ_MOD_STR, 0),
            (OBJ_MOD_INT, 8),
            (OBJ_MOD_WIS, 8),
            (OBJ_MOD_CON, 8),
            (OBJ_MOD_TUNNEL, 0),
        ] {
            attributes.modifiers[index as usize] = amount;
        }
        let mut digger = self.item(TV_DIGGING);
        let attributes = &mut digger.as_mut().unwrap().real;
        attributes.to_h = 0;
        attributes.to_d = 0;
        for (index, amount) in [
            (OBJ_MOD_STR, 4),
            (OBJ_MOD_INT, 0),
            (OBJ_MOD_WIS, 0),
            (OBJ_MOD_CON, 0),
            (OBJ_MOD_TUNNEL, 8),
        ] {
            attributes.modifiers[index as usize] = amount;
        }
        let weapon_id = gear_insert_end(&mut self.player, &mut weapon).unwrap();
        let slot_index = self.player.body.slots.unwrap().0
            + slot_by_name(&self.data.bodies.slots, &self.player, c"weapon") as usize;
        let slot = &mut self.data.bodies.slots[slot_index];
        if slot.obj.is_none() {
            self.player.upkeep.equip_cnt += 1;
        }
        slot.obj = Some(weapon_id);
        object_learn_on_wield(
            &mut self.data,
            &mut self.state,
            &mut self.messages,
            &mut self.events,
            &mut self.player,
            ObjectLocation::Listed(ObjectRef {
                container: ObjectContainer::Gear,
                id: weapon_id,
            }),
        );
        let digger_id = inven_carry(
            &mut self.data,
            &mut self.state,
            &mut self.messages,
            &mut self.events,
            &mut self.player,
            &mut digger,
            true,
            false,
        )
        .unwrap();
        (weapon_id, digger_id)
    }

    fn build_arena(&mut self, feature: i32, depth: i16) -> ChunkId {
        let cave_id = cave_new(&self.data, &mut self.state, 9, 9).unwrap();
        self.state.cave = Some(cave_id);
        for y in 0..9 {
            for x in 0..9 {
                let grid = loc(x, y);
                let feat = if grid == GRID {
                    feature
                } else if x == 0 || y == 0 || x == 8 || y == 8 {
                    FEAT_PERM
                } else {
                    FEAT_FLOOR
                };
                square_set_feat(
                    &mut self.data,
                    &mut self.player,
                    &mut self.rng,
                    &mut self.messages,
                    &mut self.events,
                    &mut self.state,
                    cave_id,
                    grid,
                    feat,
                );
            }
        }
        let cave = self.state.chunk_mut(cave_id).unwrap();
        cave.depth = i32::from(depth);
        self.player.depth = depth;
        player_place(Some(cave), Some(&mut self.player), loc(5, 4));
        let known_id = cave_new(&self.data, &mut self.state, 9, 9).unwrap();
        self.player.cave = Some(known_id);
        self.state.chunk_mut(known_id).unwrap().depth = i32::from(depth);
        cave_illuminate(&self.data, &mut self.state, &mut self.player, cave_id, true);
        self.state.character_dungeon = true;
        on_new_level(
            &mut self.data,
            &mut self.state,
            &mut self.player,
            &mut Target::default(),
            &mut self.rng,
            &mut self.messages,
            &mut self.commands,
            &mut self.events,
            &PlayerDisplay {
                character_generated: true,
                map_is_visible: &|| true,
            },
            &mut |_, _, _, _, _| false,
        );
        self.player.chp = self.player.mhp;
        self.player.chp_frac = 0;
        self.player.csp = self.player.msp;
        self.player.csp_frac = 0;
        cave_id
    }

    fn checkpoint(&self, out: &mut String, phase: &str, cave_id: ChunkId) {
        let cave = self.state.chunk(cave_id).unwrap();
        let live = square(cave, GRID).unwrap().feat;
        let known = square(self.state.chunk(self.player.cave.unwrap()).unwrap(), GRID)
            .unwrap()
            .feat;
        let weapon = equipped_item_by_slot_name(&self.data.bodies.slots, &self.player, c"weapon")
            .and_then(|id| self.player.gear_object(id));
        let item = square_object(cave, GRID).and_then(|id| cave.object(id));
        let (weapon_kind, weapon_count) =
            weapon.map_or((0, 0), |object| (object.kind.unwrap().0, object.number));
        let (item_kind, value, origin) = item.map_or((0, 0, 0), |object| {
            (object.kind.unwrap().0, object.pval, object.origin)
        });
        writeln!(out, "{phase}\t{live}\t{known}\t{}\t{}\t{}\t{}\t{weapon_kind}\t{weapon_count}\t{item_kind}\t{value}\t{origin}\t{}\t{}\t{}\t{}\t{}",
            self.player.chp, self.player.chp_frac, self.player.csp, self.player.csp_frac,
            self.player.upkeep.energy_use, self.player.upkeep.update, self.player.upkeep.redraw,
            self.rng.rand_value, message_str(&self.messages, 0).to_str().unwrap()).unwrap();
    }
}

#[test]
fn live_tunnel_action_matches_pinned_c() {
    let reference = include_str!("live-tunnel-terrain-action.tsv");
    let cases: Vec<_> = reference
        .lines()
        .filter(|row| row.starts_with("case\t"))
        .collect();
    assert_eq!(cases.len(), 9);
    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/angband/lib/gamedata");
    let user = std::env::temp_dir().join(format!(
        "angband-tunnel-terrain-action-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&user).unwrap();
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let mut actual = String::new();
    for row in cases {
        let fields: Vec<_> = row.split('\t').collect();
        let ["case", case, feat, depth, seed] = fields[..] else {
            panic!("invalid tunneling case: {row}");
        };
        let mut fixture = DiggingFixture::new(&paths);
        let (weapon_id, digger_id) = fixture.equip_tools();
        let cave_id = fixture.build_arena(feat.parse().unwrap(), depth.parse().unwrap());
        if case == "8" {
            fixture.state.turn = 5 * i32::from(fixture.data.constants.day_length);
        }
        fixture.rng.rand_quick = true;
        fixture.rng.rand_value = seed.parse().unwrap();
        writeln!(actual, "{row}").unwrap();
        fixture.checkpoint(&mut actual, "before", cave_id);
        let digger_quantity = fixture.player.gear_object(digger_id).unwrap().number;
        let continued = do_cmd_tunnel_aux(
            &mut fixture.data,
            &mut fixture.state,
            &mut fixture.player,
            &mut fixture.rng,
            &mut fixture.messages,
            &mut fixture.events,
            cave_id,
            GRID,
        );
        writeln!(actual, "repeat\t{}", u8::from(continued)).unwrap();
        fixture.checkpoint(&mut actual, "after-tunnel", cave_id);
        if case == "8" {
            let cave = fixture.state.chunk(cave_id).unwrap();
            writeln!(actual, "glow\t{}", u8::from(square_isglow(cave, GRID))).unwrap();
        }
        let from = fixture.player.grid;
        find_path(
            &fixture.data,
            &fixture.state,
            &mut TestLog,
            &mut fixture.player,
            from,
            loc(7, 7),
            None,
        );
        fixture.checkpoint(&mut actual, "after-path", cave_id);
        assert_eq!(
            equipped_item_by_slot_name(&fixture.data.bodies.slots, &fixture.player, c"weapon"),
            Some(weapon_id)
        );
        assert_eq!(
            fixture.player.gear_object(digger_id).unwrap().number,
            digger_quantity
        );
    }
    std::fs::remove_dir_all(user).unwrap();
    assert_eq!(actual, reference);
}
