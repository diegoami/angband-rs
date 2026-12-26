/* Numeric first-wear and repeated-wear evidence through the pinned oracle. */
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "message.h"
#include "obj-curse.h"
#include "obj-knowledge.h"
#include "obj-properties.h"
#include "obj-tval.h"
#include "player.h"
#include "project.h"
#include "z-quark.h"

extern struct init_module rune_module;

int main(void)
{
	static struct angband_constants constants = {
		.curse_max = 5, .ordinary_kind_max = 2,
		.property_max = OF_MAX + OBJ_MOD_MAX,
	};
	static struct obj_property properties[OF_MAX + OBJ_MOD_MAX];
	static struct projection elements[ELEM_HIGH_MAX];
	struct object templates[4] = { { .to_a = -1 }, { .to_a = -2 }, { 0 }, { 0 } };
	struct curse curse_table[] = {
		{ 0 }, { .name = "first", .obj = &templates[0] },
		{ .name = "second", .obj = &templates[1] },
		{ .name = "third", .obj = &templates[2] },
		{ .name = "hidden", .obj = &templates[3] },
	};
	struct object_kind kind = { .kidx = 1, .tval = TV_FLASK, .name = "sample", .aware = true };
	struct curse_data learned_curses[5] = { 0 };
	struct curse_data active[] = { { 0 }, { .power = 7 }, { .power = 8 },
		{ .power = 9 }, { .power = 10 } };
	struct object learned = { .curses = learned_curses };
	struct object known = {
		.kind = &kind, .tval = TV_FLASK, .number = 1, .notice = OBJ_NOTICE_ASSESSED
	};
	struct object item = {
		.kind = &kind, .tval = TV_FLASK, .number = 1, .to_a = -3,
		.curses = active, .known = &known,
	};
	struct player_upkeep upkeep = { 0 };
	struct player actor = { .obj_k = &learned, .gear = &item, .gear_k = &known, .upkeep = &upkeep };

	z_info = &constants;
	obj_properties = properties;
	projections = elements;
	curses = curse_table;
	player = &actor;
	for (int i = 1; i < OF_MAX; ++i) {
		properties[i] = (struct obj_property){
			.type = OBJ_PROPERTY_FLAG, .index = i, .subtype = OFT_NONE,
		};
	}
	properties[OF_SUST_STR].subtype = OFT_SUST;
	properties[OF_SUST_STR].name = "sustain";
	properties[OF_FREE_ACT].subtype = OFT_PROT;
	properties[OF_FREE_ACT].id_type = OFID_WIELD;
	properties[OF_FREE_ACT].name = "visible";
	properties[OF_REGEN].subtype = OFT_PROT;
	properties[OF_REGEN].id_type = OFID_TIMED;
	properties[OF_REGEN].name = "hidden";
	for (int i = 0; i < OBJ_MOD_MAX; ++i) {
		properties[OF_MAX + i] = (struct obj_property){
			.type = OBJ_PROPERTY_MOD, .index = i, .name = "modifier",
		};
	}
	properties[OF_MAX + OBJ_MOD_STR].name = "modifier zero";
	properties[OF_MAX + OBJ_MOD_INT].name = "modifier one";
	for (int i = 0; i < ELEM_HIGH_MAX; ++i) elements[i].name = "element";
	templates[0].modifiers[OBJ_MOD_INT] = -1;
	templates[2].el_info[ELEM_FIRE].res_level = -1;
	templates[3].el_info[ELEM_COLD].res_level = -1;
	learned.el_info[ELEM_FIRE].res_level = 1;
	item.modifiers[OBJ_MOD_STR] = 2;
	item.modifiers[OBJ_MOD_INT] = -1;
	of_on(item.flags, OF_SUST_STR);
	of_on(item.flags, OF_FREE_ACT);
	of_on(item.flags, OF_REGEN);
	messages_init();
	quarks_init();
	rune_module.init();
	for (int i = 0; i < 2; ++i) {
		object_learn_on_wield(&actor, &item);
		printf("wear-knowledge %d %d %d %d %d %d %d %d%d%d %d%d%d%d %d\n", i,
			!!(known.notice & OBJ_NOTICE_WORN), kind.tried, kind.everseen,
			known.to_a, known.modifiers[OBJ_MOD_STR], known.modifiers[OBJ_MOD_INT],
			of_has(learned.flags, OF_SUST_STR), of_has(learned.flags, OF_FREE_ACT),
			of_has(learned.flags, OF_REGEN), learned_curses[1].power, learned_curses[2].power,
			learned_curses[3].power, learned_curses[4].power, messages_num());
	}
	mem_free(known.curses);
	rune_module.cleanup();
	quarks_free();
	messages_free();
	return 0;
}
