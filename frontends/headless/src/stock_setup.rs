//! Setup operations used by stock terminal character replay.

use angband::list::origins::ORIGIN_DROP_WIZARD;
use angband::obj::gear::{inven_carry, inven_carry_num};
use angband::obj::knowledge::object_set_base_known;
use angband::obj::make::object_prep;
use angband::obj::types::{DetachedObject, Object};
use angband::obj::util::convert_depth_to_origin;
use angband::player::calcs::{update_stuff, PlayerDisplay};
use angband::player::types::PY_MAX_LEVEL;
use angband::types::misc::{Aspect, ObjectKindId};

use crate::stock_birth::StockCharacter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockSetupError {
    Level,
    ObjectKind,
    ObjectCount,
    Inventory,
}

impl StockCharacter {
    /// Apply the `level` branch of `engine/frontend/main-oracle.c:set_player_field`.
    pub fn set_replay_level(
        &mut self,
        level: i16,
        display: &PlayerDisplay<'_>,
    ) -> Result<(), StockSetupError> {
        if !(1..=PY_MAX_LEVEL as i16).contains(&level) {
            return Err(StockSetupError::Level);
        }

        // PU_BONUS | PU_HP | PU_MANA | PU_SPELLS | PU_INVEN (src/player-calcs.h).
        const SETUP_UPDATE: u32 = 0x0000_021d;
        self.player.lev = level;
        self.player.max_lev = level;
        self.player.upkeep.update |= SETUP_UPDATE;
        self.update_after_setup(display);
        Ok(())
    }

    /// Apply the `give-object` command for a resolved kind from the game catalogue.
    pub fn give_replay_object(
        &mut self,
        kind: ObjectKindId,
        count: Option<u8>,
        display: &PlayerDisplay<'_>,
    ) -> Result<(), StockSetupError> {
        let kind = self
            .data
            .object_kinds
            .records
            .get(kind.0 as usize)
            .filter(|kind| kind.name.is_some())
            .ok_or(StockSetupError::ObjectKind)?;
        let base = kind
            .base
            .and_then(|base| self.data.object_bases.get(base.0 as usize))
            .ok_or(StockSetupError::ObjectKind)?;

        // engine/frontend/main-oracle.c:new_scenario_object:942-958.
        let depth = i32::from(self.player.depth);
        if count.is_some_and(|count| count == 0 || i32::from(count) > base.max_stack) {
            return Err(StockSetupError::ObjectCount);
        }
        let mut rng = self.rng.clone();
        let mut real = Object::default();
        object_prep(
            &self.data,
            &mut rng,
            &mut real,
            kind,
            depth,
            Aspect::RANDOMISE,
        );
        if let Some(count) = count {
            real.number = count;
        }
        let mut known = Object::default();
        object_set_base_known(
            &self.data,
            self.player
                .obj_k
                .as_deref()
                .expect("a stock character has rune knowledge"),
            &real,
            &mut known,
        );
        real.origin = ORIGIN_DROP_WIZARD as u8;
        real.origin_depth = convert_depth_to_origin(depth);
        if inven_carry_num(
            &self.data,
            &self.state.quarks,
            &mut self.messages,
            &mut self.events,
            &self.player,
            &real,
            Some(&known),
        ) != i32::from(real.number)
        {
            return Err(StockSetupError::Inventory);
        }
        // The script allows absorption and does not emit a pickup message.
        let mut pair = Some(DetachedObject {
            real,
            known: Some(known),
        });
        inven_carry(
            &mut self.data,
            &mut self.state,
            &mut self.messages,
            &mut self.events,
            &mut self.player,
            &mut pair,
            true,
            false,
        )
        .ok_or(StockSetupError::Inventory)?;
        self.rng = rng;
        // The engine carry has rebuilt inventory. Dispatch the rest of the C upkeep.
        self.update_after_setup(display);
        Ok(())
    }

    fn update_after_setup(&mut self, display: &PlayerDisplay<'_>) {
        update_stuff(
            &mut self.data,
            &mut self.state,
            &mut self.rng,
            &mut self.messages,
            &mut self.commands,
            &mut self.events,
            display,
            &mut self.player,
        );
    }
}
