/*
 * dump_data.c -- deterministic static-data capture from the pinned oracle.
 *
 * The output is a JSON Lines stream.  Entries contain C records under
 * "fields"; pointers are represented by table/index references or by nested
 * arrays in linked-list order.  Guarded read-only seams expose private live
 * records without locating their storage by address.  No address, padding
 * byte, wall clock value, or uninitialised trailing array element is emitted.
 */
#include "dump_data.h"

#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "game-world.h"
#include "generate.h"
#include "hint.h"
#include "init.h"
#include "mon-blows.h"
#include "mon-init.h"
#include "mon-lore.h"
#include "mon-summon.h"
#include "monster.h"
#include "obj-curse.h"
#include "obj-ignore.h"
#include "obj-knowledge.h"
#include "obj-properties.h"
#include "obj-slays.h"
#include "object.h"
#include "oracle-read.h"
#include "player-quest.h"
#include "player-timed.h"
#include "player.h"
#include "project.h"
#include "randname.h"
#include "store.h"
#include "trap.h"
#include "ui-entry-combiner.h"
#include "ui-entry-renderers.h"
#include "ui-entry.h"
#include "ui-event.h"
#include "ui-keymap.h"
#include "ui-knowledge.h"
#include "ui-prefs.h"
#include "z-dice.h"
#include "z-expression.h"
#include "z-util.h"

#include <inttypes.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* These parser-owned types are deliberately private in upstream's .c files.
 * Completing the already-declared tags here lets the read seam inspect live
 * records without modifying or re-running the oracle's parsers. */
struct dice_expression_entry_s {
	const char *name;
	const expression_t *expression;
};

struct dice_s {
	int b, x, y, m;
	bool ex_b, ex_x, ex_y, ex_m;
	struct dice_expression_entry_s *expressions;
};

struct expression_operation_s {
	uint8_t operator;
	int16_t operand;
};

struct expression_s {
	expression_base_value_f base_value;
	size_t operation_count;
	size_t operations_size;
	expression_operation_t *operations;
};

#define DUMP_MAX_SHORTENED 10
#define DUMP_DICE_MAX_EXPRESSIONS 4
#define DUMP_SHORTENED_BUFFER \
	(DUMP_MAX_SHORTENED + \
	 (DUMP_MAX_SHORTENED * (DUMP_MAX_SHORTENED + 1)) / 2)

struct category_reference {
	const char *name;
	int priority;
	bool priority_set;
};

struct bound_object_property {
	int type;
	int index;
	int value;
	bool have_value;
	bool isaux;
};

struct bound_player_ability {
	struct player_ability *ability;
	int value;
	bool have_value;
	bool isaux;
};

struct ui_entry {
	char *name;
	struct category_reference *categories;
	struct bound_object_property *obj_props;
	struct bound_player_ability *p_abilities;
	wchar_t *label;
	wchar_t *shortened_labels[DUMP_MAX_SHORTENED];
	wchar_t shortened_buffer[DUMP_SHORTENED_BUFFER];
	int nshortened[DUMP_MAX_SHORTENED];
	int nlabel;
	int renderer_index;
	int combiner_index;
	int default_priority;
	int param_index;
	int flags;
	int n_category;
	int nalloc_category;
	int n_obj_prop;
	int nalloc_obj_prop;
	int n_p_ability;
	int nalloc_p_ability;
};

/* Verified field-for-field against ui-entry-renderers.c, ui-visuals.c and
 * obj-make.c at the pinned engine revision.  The read seam returns these
 * types; no private storage is located by address. */
struct renderer_info {
	char *name;
	char *comb_rend_nm;
	int *colors;
	int *label_colors;
	wchar_t *symbols;
	wchar_t *units_label;
	const struct backend_info *backend;
	int combined_renderer_index;
	int combiner_index;
	int ncolors;
	int nlabcolors;
	int nsym;
	int ndigit;
	int sign;
	int units_nlabel;
};

struct visuals_color_cycle {
	uint8_t *steps;
	size_t max_steps;
	char *cycle_name;
	uint8_t invalid_color;
};

struct visuals_cycle_group {
	struct visuals_color_cycle **cycles;
	size_t max_cycles;
	char *group_name;
};

struct visuals_cycler {
	struct visuals_cycle_group **groups;
	size_t max_groups;
};

struct visuals_flicker {
	uint8_t *cycles;
	size_t max_cycles;
	size_t colors_per_cycle;
};

struct money {
	char *name;
	int type;
};

extern struct chest_trap *chest_traps;
extern struct summon *summons;
extern struct monster_base *shape_base;

struct data_dump {
	FILE *file;
	bool ok;
	char path[1024];
};

struct fields {
	struct data_dump *out;
	int count;
};

static void dump_printf(struct data_dump *out, const char *fmt, ...)
{
	va_list ap;

	if (!out->ok) return;
	va_start(ap, fmt);
	if (vfprintf(out->file, fmt, ap) < 0) out->ok = false;
	va_end(ap);
}

static void json_string(struct data_dump *out, const char *text)
{
	const unsigned char *p = (const unsigned char *)text;

	if (!text) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "\"");
	while (*p) {
		unsigned char c = *p++;
		switch (c) {
			case '"': dump_printf(out, "\\\""); break;
			case '\\': dump_printf(out, "\\\\"); break;
			case '\b': dump_printf(out, "\\b"); break;
			case '\f': dump_printf(out, "\\f"); break;
			case '\n': dump_printf(out, "\\n"); break;
			case '\r': dump_printf(out, "\\r"); break;
			case '\t': dump_printf(out, "\\t"); break;
			default:
				if (c < 0x20 || c == 0x7f)
					dump_printf(out, "\\u%04x", (unsigned)c);
				else
					dump_printf(out, "%c", (char)c);
				break;
		}
	}
	dump_printf(out, "\"");
}

static void json_int(struct data_dump *out, intmax_t value)
{
	dump_printf(out, "%" PRIdMAX, value);
}

static void json_uint(struct data_dump *out, uintmax_t value)
{
	dump_printf(out, "%" PRIuMAX, value);
}

static void json_bool(struct data_dump *out, bool value)
{
	dump_printf(out, value ? "true" : "false");
}

static void json_bits(struct data_dump *out, const bitflag *bits, size_t count)
{
	size_t i;

	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(out, ",");
		json_uint(out, bits[i]);
	}
	dump_printf(out, "]");
}

static void json_wchars(struct data_dump *out, const wchar_t *text, size_t count)
{
	size_t i;

	if (!text) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(out, ",");
		json_uint(out, (uint32_t)text[i]);
	}
	dump_printf(out, "]");
}

static void field_start(struct fields *fields, const char *name)
{
	dump_printf(fields->out, fields->count++ ? "," : "");
	json_string(fields->out, name);
	dump_printf(fields->out, ":");
}

static void field_int(struct fields *fields, const char *name, intmax_t value)
{
	field_start(fields, name);
	json_int(fields->out, value);
}

static void field_uint(struct fields *fields, const char *name, uintmax_t value)
{
	field_start(fields, name);
	json_uint(fields->out, value);
}

static void field_bool(struct fields *fields, const char *name, bool value)
{
	field_start(fields, name);
	json_bool(fields->out, value);
}

static void field_string(struct fields *fields, const char *name,
	const char *value)
{
	field_start(fields, name);
	json_string(fields->out, value);
}

static void field_freed_string(struct fields *fields, const char *name,
	const char *value)
{
	field_start(fields, name);
	if (!value) {
		dump_printf(fields->out, "null");
		return;
	}
	/* mon-init.c frees friend names after resolving race, without clearing
	 * the pointer.  Preserve that state without dereferencing freed memory. */
	dump_printf(fields->out, "{\"status\":\"freed-parser-string\"}");
}

static void field_bits(struct fields *fields, const char *name,
	const bitflag *bits, size_t count)
{
	field_start(fields, name);
	json_bits(fields->out, bits, count);
}

static void field_ref(struct fields *fields, const char *name,
	const void *pointer, const char *table, intmax_t index)
{
	field_start(fields, name);
	if (!pointer) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "{\"table\":");
	json_string(fields->out, table);
	dump_printf(fields->out, ",\"index\":");
	json_int(fields->out, index);
	dump_printf(fields->out, "}");
}

static void field_id_ref(struct fields *fields, const char *name,
	const void *pointer, const char *table, intmax_t id)
{
	field_start(fields, name);
	if (!pointer) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "{\"table\":");
	json_string(fields->out, table);
	dump_printf(fields->out, ",\"id\":");
	json_int(fields->out, id);
	dump_printf(fields->out, "}");
}

static void field_named_ref(struct fields *fields, const char *name,
	const void *pointer, const char *table, intmax_t index, const char *id)
{
	field_start(fields, name);
	if (!pointer) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "{\"table\":");
	json_string(fields->out, table);
	dump_printf(fields->out, ",\"index\":");
	json_int(fields->out, index);
	dump_printf(fields->out, ",\"name\":");
	json_string(fields->out, id);
	dump_printf(fields->out, "}");
}

static void field_stale_ref(struct fields *fields, const char *name,
	const void *pointer, const char *table)
{
	field_start(fields, name);
	if (!pointer) {
		dump_printf(fields->out, "null");
		return;
	}
	/* obj-init.c leaves these links pointing into its freed parse list.  The
	 * non-null state is data; the dangling address is deliberately not read. */
	dump_printf(fields->out, "{\"table\":");
	json_string(fields->out, table);
	dump_printf(fields->out, ",\"status\":\"freed-parser-link\"}");
}

static void field_int_array(struct fields *fields, const char *name,
	const int *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		json_int(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void field_int16_array(struct fields *fields, const char *name,
	const int16_t *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		json_int(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void field_uint8_array(struct fields *fields, const char *name,
	const uint8_t *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		json_uint(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void field_bool_array(struct fields *fields, const char *name,
	const bool *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		json_bool(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void field_string_array(struct fields *fields, const char *name,
	const char *const *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		json_string(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void value_random(struct data_dump *out, random_value value)
{
	dump_printf(out, "{\"base\":");
	json_int(out, value.base);
	dump_printf(out, ",\"dice\":");
	json_int(out, value.dice);
	dump_printf(out, ",\"sides\":");
	json_int(out, value.sides);
	dump_printf(out, ",\"m_bonus\":");
	json_int(out, value.m_bonus);
	dump_printf(out, "}");
}

static void field_random(struct fields *fields, const char *name,
	random_value value)
{
	field_start(fields, name);
	value_random(fields->out, value);
}

static void field_random_array(struct fields *fields, const char *name,
	const random_value *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		value_random(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void value_element(struct data_dump *out, struct element_info value)
{
	dump_printf(out, "{\"res_level\":");
	json_int(out, value.res_level);
	dump_printf(out, ",\"flags\":");
	json_uint(out, value.flags);
	dump_printf(out, "}");
}

static void field_element_array(struct fields *fields, const char *name,
	const struct element_info *values, size_t count)
{
	size_t i;

	field_start(fields, name);
	if (!values) {
		dump_printf(fields->out, "null");
		return;
	}
	dump_printf(fields->out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(fields->out, ",");
		value_element(fields->out, values[i]);
	}
	dump_printf(fields->out, "]");
}

static void value_expression(struct data_dump *out, const expression_t *expression)
{
	static const char *const base_names[] = {
		"SPELL_POWER", "PLAYER_LEVEL", "DUNGEON_LEVEL", "MAX_SIGHT",
		"WEAPON_DAMAGE", "PLAYER_HP", "MONSTER_PERCENT_HP_GONE"
	};
	const char *base_name = NULL;
	size_t i;

	if (!expression) {
		dump_printf(out, "null");
		return;
	}
	for (i = 0; i < sizeof(base_names) / sizeof(base_names[0]); ++i) {
		if (expression->base_value == effect_value_base_by_name(base_names[i])) {
			base_name = base_names[i];
			break;
		}
	}
	if (expression->base_value && !base_name) out->ok = false;
	dump_printf(out, "{\"base_value\":");
	json_string(out, base_name);
	dump_printf(out, ",\"operation_count\":");
	json_uint(out, expression->operation_count);
	dump_printf(out, ",\"operations_size\":");
	json_uint(out, expression->operations_size);
	dump_printf(out, ",\"operations\":");
	if (!expression->operations) {
		dump_printf(out, "null");
	} else {
		dump_printf(out, "[");
		for (i = 0; i < expression->operation_count; ++i) {
			if (i) dump_printf(out, ",");
			dump_printf(out, "{\"operator\":");
			json_uint(out, expression->operations[i].operator);
			dump_printf(out, ",\"operand\":");
			json_int(out, expression->operations[i].operand);
			dump_printf(out, "}");
		}
		dump_printf(out, "]");
	}
	dump_printf(out, "}");
}

static void value_dice(struct data_dump *out, const dice_t *dice)
{
	int i;

	if (!dice) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "{\"b\":");
	json_int(out, dice->b);
	dump_printf(out, ",\"x\":");
	json_int(out, dice->x);
	dump_printf(out, ",\"y\":");
	json_int(out, dice->y);
	dump_printf(out, ",\"m\":");
	json_int(out, dice->m);
	dump_printf(out, ",\"ex_b\":");
	json_bool(out, dice->ex_b);
	dump_printf(out, ",\"ex_x\":");
	json_bool(out, dice->ex_x);
	dump_printf(out, ",\"ex_y\":");
	json_bool(out, dice->ex_y);
	dump_printf(out, ",\"ex_m\":");
	json_bool(out, dice->ex_m);
	dump_printf(out, ",\"expressions\":");
	if (!dice->expressions) {
		dump_printf(out, "null");
	} else {
		dump_printf(out, "[");
		for (i = 0; i < DUMP_DICE_MAX_EXPRESSIONS; ++i) {
			if (i) dump_printf(out, ",");
			dump_printf(out, "{\"name\":");
			json_string(out, dice->expressions[i].name);
			dump_printf(out, ",\"expression\":");
			value_expression(out, dice->expressions[i].expression);
			dump_printf(out, "}");
		}
		dump_printf(out, "]");
	}
	dump_printf(out, "}");
}

static void value_effect_list(struct data_dump *out, const struct effect *effect)
{
	int index = 0;

	if (!effect) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (effect) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (effect->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"index\":");
		json_uint(out, effect->index);
		dump_printf(out, ",\"dice\":");
		value_dice(out, effect->dice);
		dump_printf(out, ",\"y\":");
		json_int(out, effect->y);
		dump_printf(out, ",\"x\":");
		json_int(out, effect->x);
		dump_printf(out, ",\"subtype\":");
		json_int(out, effect->subtype);
		dump_printf(out, ",\"radius\":");
		json_int(out, effect->radius);
		dump_printf(out, ",\"other\":");
		json_int(out, effect->other);
		dump_printf(out, ",\"msg\":");
		json_string(out, effect->msg);
		dump_printf(out, "}");
		effect = effect->next;
		++index;
	}
	dump_printf(out, "]");
}

static void field_effect(struct fields *fields, const char *name,
	const struct effect *effect)
{
	field_start(fields, name);
	value_effect_list(fields->out, effect);
}

static void table_summary(struct data_dump *out, const char *table, size_t count)
{
	dump_printf(out, "{\"record\":\"table\",\"table\":");
	json_string(out, table);
	dump_printf(out, ",\"count\":");
	json_uint(out, count);
	dump_printf(out, "}\n");
}

static void entry_start(struct data_dump *out, struct fields *fields,
	const char *table, intmax_t index)
{
	dump_printf(out, "{\"record\":\"entry\",\"table\":");
	json_string(out, table);
	dump_printf(out, ",\"index\":");
	json_int(out, index);
	dump_printf(out, ",\"fields\":{");
	fields->out = out;
	fields->count = 0;
}

static void entry_end(struct data_dump *out)
{
	dump_printf(out, "}}\n");
}

static int monster_base_index(const struct monster_base *base)
{
	const struct monster_base *cursor;
	int index = 0;

	for (cursor = rb_info; cursor; cursor = cursor->next, ++index)
		if (cursor == base) return index;
	return -1;
}

static int flavor_count(void)
{
	const struct flavor *flavor;
	int count = 0;

	for (flavor = flavors; flavor; flavor = flavor->next) ++count;
	return count;
}

static int flavor_max_index(void)
{
	const struct flavor *flavor;
	int maximum = -1;

	for (flavor = flavors; flavor; flavor = flavor->next)
		if ((int)flavor->fidx > maximum) maximum = (int)flavor->fidx;
	return maximum;
}

static int magic_realm_index(const struct magic_realm *realm)
{
	const struct magic_realm *cursor;
	int index = 0;

	for (cursor = realms; cursor; cursor = cursor->next, ++index)
		if (cursor == realm) return index;
	return -1;
}

static int player_ability_index(const struct player_ability *ability)
{
	const struct player_ability *cursor;
	int index = 0;

	for (cursor = player_abilities; cursor; cursor = cursor->next, ++index)
		if (cursor == ability) return index;
	return -1;
}

static void value_critical_levels(struct data_dump *out,
	const struct critical_level *level)
{
	int index = 0;

	if (!level) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (level) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (level->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"cutoff\":");
		json_int(out, level->cutoff);
		dump_printf(out, ",\"mult\":");
		json_int(out, level->mult);
		dump_printf(out, ",\"add\":");
		json_int(out, level->add);
		dump_printf(out, ",\"msgt\":");
		json_int(out, level->msgt);
		dump_printf(out, "}");
		level = level->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_o_critical_levels(struct data_dump *out,
	const struct o_critical_level *level)
{
	int index = 0;

	if (!level) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (level) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (level->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"chance\":");
		json_uint(out, level->chance);
		dump_printf(out, ",\"added_dice\":");
		json_uint(out, level->added_dice);
		dump_printf(out, ",\"msgt\":");
		json_int(out, level->msgt);
		dump_printf(out, "}");
		level = level->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_rational(struct data_dump *out, struct my_rational value)
{
	dump_printf(out, "{\"n\":");
	json_uint(out, value.n);
	dump_printf(out, ",\"d\":");
	json_uint(out, value.d);
	dump_printf(out, "}");
}

static void dump_z_info(struct data_dump *out)
{
	struct fields f;
	const struct angband_constants *z = z_info;

	if (!z) {
		out->ok = false;
		return;
	}
	table_summary(out, "z_info", 1);
	entry_start(out, &f, "z_info", 0);
#define Z_UINT(member) field_uint(&f, #member, z->member)
	Z_UINT(store_max); Z_UINT(trap_max); Z_UINT(k_max); Z_UINT(a_max);
	Z_UINT(e_max); Z_UINT(r_max); Z_UINT(mp_max); Z_UINT(s_max);
	Z_UINT(pit_max); Z_UINT(act_max); Z_UINT(curse_max); Z_UINT(slay_max);
	Z_UINT(brand_max); Z_UINT(mon_blows_max); Z_UINT(blow_methods_max);
	Z_UINT(blow_effects_max); Z_UINT(equip_slots_max); Z_UINT(profile_max);
	Z_UINT(quest_max); Z_UINT(projection_max); Z_UINT(calculation_max);
	Z_UINT(property_max); Z_UINT(ordinary_kind_max); Z_UINT(shape_max);
	Z_UINT(level_monster_max); Z_UINT(alloc_monster_chance);
	Z_UINT(level_monster_min); Z_UINT(town_monsters_day);
	Z_UINT(town_monsters_night); Z_UINT(repro_monster_max);
	Z_UINT(ood_monster_chance); Z_UINT(ood_monster_amount);
	Z_UINT(monster_group_max); Z_UINT(monster_group_dist);
	Z_UINT(glyph_hardness); Z_UINT(repro_monster_rate);
	Z_UINT(life_drain_percent); Z_UINT(flee_range); Z_UINT(turn_range);
	Z_UINT(level_room_max); Z_UINT(level_door_max); Z_UINT(wall_pierce_max);
	Z_UINT(tunn_grid_max); Z_UINT(room_item_av); Z_UINT(both_item_av);
	Z_UINT(both_gold_av); Z_UINT(level_pit_max); Z_UINT(max_depth);
	Z_UINT(day_length); Z_UINT(dungeon_hgt); Z_UINT(dungeon_wid);
	Z_UINT(town_hgt); Z_UINT(town_wid); Z_UINT(feeling_total);
	Z_UINT(feeling_need); Z_UINT(stair_skip); Z_UINT(move_energy);
	Z_UINT(pack_size); Z_UINT(quiver_size); Z_UINT(quiver_slot_size);
	Z_UINT(thrown_quiver_mult); Z_UINT(floor_size); Z_UINT(store_inven_max);
	Z_UINT(store_turns); Z_UINT(store_shuffle); Z_UINT(store_magic_level);
	Z_UINT(max_obj_depth); Z_UINT(great_obj); Z_UINT(great_ego);
	Z_UINT(fuel_torch); Z_UINT(fuel_lamp); Z_UINT(default_lamp);
	Z_UINT(max_sight); Z_UINT(max_range); Z_UINT(start_gold);
	Z_UINT(food_value); Z_UINT(lore_cast_threshold);
#undef Z_UINT
#define Z_INT(member) field_int(&f, #member, z->member)
	Z_INT(m_crit_debuff_toh); Z_INT(m_crit_chance_weight_scl);
	Z_INT(m_crit_chance_toh_scl); Z_INT(m_crit_chance_level_scl);
	Z_INT(m_crit_chance_toh_skill_scl); Z_INT(m_crit_chance_offset);
	Z_INT(m_crit_chance_range); Z_INT(m_crit_power_weight_scl);
	Z_INT(m_crit_power_random);
	field_start(&f, "m_crit_level_head");
	value_critical_levels(out, z->m_crit_level_head);
	Z_INT(r_crit_debuff_toh); Z_INT(r_crit_chance_weight_scl);
	Z_INT(r_crit_chance_toh_scl); Z_INT(r_crit_chance_level_scl);
	Z_INT(r_crit_chance_launched_toh_skill_scl);
	Z_INT(r_crit_chance_thrown_toh_skill_scl); Z_INT(r_crit_chance_offset);
	Z_INT(r_crit_chance_range); Z_INT(r_crit_power_weight_scl);
	Z_INT(r_crit_power_random);
	field_start(&f, "r_crit_level_head");
	value_critical_levels(out, z->r_crit_level_head);
	Z_INT(o_m_crit_debuff_toh); Z_INT(o_m_crit_power_toh_scl_num);
	Z_INT(o_m_crit_power_toh_scl_den); Z_INT(o_m_crit_chance_power_scl_num);
	Z_INT(o_m_crit_chance_power_scl_den); Z_INT(o_m_crit_chance_add_den);
	field_start(&f, "o_m_crit_level_head");
	value_o_critical_levels(out, z->o_m_crit_level_head);
	field_start(&f, "o_m_max_added");
	value_rational(out, z->o_m_max_added);
	Z_INT(o_r_crit_debuff_toh); Z_INT(o_r_crit_power_launched_toh_scl_num);
	Z_INT(o_r_crit_power_launched_toh_scl_den);
	Z_INT(o_r_crit_power_thrown_toh_scl_num);
	Z_INT(o_r_crit_power_thrown_toh_scl_den);
	Z_INT(o_r_crit_chance_power_scl_num); Z_INT(o_r_crit_chance_power_scl_den);
	Z_INT(o_r_crit_chance_add_den);
	field_start(&f, "o_r_crit_level_head");
	value_o_critical_levels(out, z->o_r_crit_level_head);
	field_start(&f, "o_r_max_added");
	value_rational(out, z->o_r_max_added);
	Z_INT(max_hearing);
#undef Z_INT
	entry_end(out);
}

static void value_object(struct data_dump *out, const struct object *object)
{
	struct fields f;

	if (!object) {
		dump_printf(out, "null");
		return;
	}
	f.out = out;
	f.count = 0;
	dump_printf(out, "{");
#define OBJ_REF(member, table, id) \
	field_ref(&f, #member, object->member, table, \
		object->member ? (intmax_t)(id) : 0)
	OBJ_REF(kind, "objects", object->kind->kidx);
	OBJ_REF(ego, "egos", object->ego->eidx);
	OBJ_REF(artifact, "artifacts", object->artifact->aidx);
	OBJ_REF(prev, "object", object->prev->oidx);
	OBJ_REF(next, "object", object->next->oidx);
	OBJ_REF(known, "object", object->known->oidx);
#undef OBJ_REF
	field_uint(&f, "oidx", object->oidx);
	field_start(&f, "grid");
	dump_printf(out, "{\"x\":");
	json_int(out, object->grid.x);
	dump_printf(out, ",\"y\":");
	json_int(out, object->grid.y);
	dump_printf(out, "}");
#define OBJ_INT(member) field_int(&f, #member, object->member)
	OBJ_INT(tval); OBJ_INT(sval); OBJ_INT(pval); OBJ_INT(weight);
	OBJ_INT(dd); OBJ_INT(ds); OBJ_INT(ac); OBJ_INT(to_a); OBJ_INT(to_h);
	OBJ_INT(to_d);
#undef OBJ_INT
	field_bits(&f, "flags", object->flags, OF_SIZE);
	field_int16_array(&f, "modifiers", object->modifiers, OBJ_MOD_MAX);
	field_element_array(&f, "el_info", object->el_info, ELEM_MAX);
	field_bool_array(&f, "brands", object->brands, z_info->brand_max);
	field_bool_array(&f, "slays", object->slays, z_info->slay_max);
	field_start(&f, "curses");
	if (!object->curses) {
		dump_printf(out, "null");
	} else {
		int i;
		dump_printf(out, "[");
		for (i = 0; i < z_info->curse_max; ++i) {
			if (i) dump_printf(out, ",");
			dump_printf(out, "{\"power\":");
			json_int(out, object->curses[i].power);
			dump_printf(out, ",\"timeout\":");
			json_int(out, object->curses[i].timeout);
			dump_printf(out, "}");
		}
		dump_printf(out, "]");
	}
	field_effect(&f, "effect", object->effect);
	field_string(&f, "effect_msg", object->effect_msg);
	field_ref(&f, "activation", object->activation, "activations",
		object->activation ? object->activation->index : 0);
	field_random(&f, "time", object->time);
#define OBJ_INT(member) field_int(&f, #member, object->member)
	OBJ_INT(timeout); OBJ_INT(number); OBJ_INT(notice); OBJ_INT(held_m_idx);
	OBJ_INT(mimicking_m_idx); OBJ_INT(origin); OBJ_INT(origin_depth);
#undef OBJ_INT
	field_ref(&f, "origin_race", object->origin_race, "monsters",
		object->origin_race ? (intmax_t)object->origin_race->ridx : 0);
	field_int(&f, "note", object->note);
	dump_printf(out, "}");
}

static void dump_object_bases(struct data_dump *out)
{
	int i;

	table_summary(out, "object_bases", TV_MAX);
	for (i = 0; i < TV_MAX; ++i) {
		const struct object_base *base = &kb_info[i];
		struct fields f;
		entry_start(out, &f, "object_bases", i);
		field_string(&f, "name", base->name);
		field_int(&f, "tval", base->tval);
		field_stale_ref(&f, "next", base->next, "object_bases");
		field_int(&f, "attr", base->attr);
		field_bits(&f, "flags", base->flags, OF_SIZE);
		field_bits(&f, "kind_flags", base->kind_flags, KF_SIZE);
		field_element_array(&f, "el_info", base->el_info, ELEM_MAX);
		field_int(&f, "break_perc", base->break_perc);
		field_int(&f, "max_stack", base->max_stack);
		field_int(&f, "num_svals", base->num_svals);
		entry_end(out);
	}
}

static void dump_slays(struct data_dump *out)
{
	int i;

	table_summary(out, "slays", z_info->slay_max);
	for (i = 0; i < z_info->slay_max; ++i) {
		const struct slay *slay = &slays[i];
		struct fields f;
		entry_start(out, &f, "slays", i);
		field_string(&f, "code", slay->code);
		field_string(&f, "name", slay->name);
		field_string(&f, "base", slay->base);
		field_string(&f, "melee_verb", slay->melee_verb);
		field_string(&f, "range_verb", slay->range_verb);
		field_int(&f, "race_flag", slay->race_flag);
		field_int(&f, "multiplier", slay->multiplier);
		field_int(&f, "o_multiplier", slay->o_multiplier);
		field_int(&f, "power", slay->power);
		field_ref(&f, "next", slay->next, "slays",
			slay->next ? (intmax_t)(slay->next - slays) : 0);
		entry_end(out);
	}
}

static void dump_brands(struct data_dump *out)
{
	int i;

	table_summary(out, "brands", z_info->brand_max);
	for (i = 0; i < z_info->brand_max; ++i) {
		const struct brand *brand = &brands[i];
		struct fields f;
		entry_start(out, &f, "brands", i);
		field_string(&f, "code", brand->code);
		field_string(&f, "name", brand->name);
		field_string(&f, "verb", brand->verb);
		field_int(&f, "resist_flag", brand->resist_flag);
		field_int(&f, "vuln_flag", brand->vuln_flag);
		field_int(&f, "multiplier", brand->multiplier);
		field_int(&f, "o_multiplier", brand->o_multiplier);
		field_int(&f, "power", brand->power);
		field_ref(&f, "next", brand->next, "brands",
			brand->next ? (intmax_t)(brand->next - brands) : 0);
		entry_end(out);
	}
}

static void dump_curses(struct data_dump *out)
{
	int i;

	table_summary(out, "curses", z_info->curse_max);
	for (i = 0; i < z_info->curse_max; ++i) {
		const struct curse *curse = &curses[i];
		struct fields f;
		entry_start(out, &f, "curses", i);
		field_ref(&f, "next", curse->next, "curses",
			curse->next ? (intmax_t)(curse->next - curses) : 0);
		field_string(&f, "name", curse->name);
		field_bool_array(&f, "poss", curse->poss, TV_MAX);
		field_start(&f, "obj");
		value_object(out, curse->obj);
		field_string(&f, "conflict", curse->conflict);
		field_bits(&f, "conflict_flags", curse->conflict_flags, OF_SIZE);
		field_string(&f, "desc", curse->desc);
		entry_end(out);
	}
}

static void dump_object_kinds(struct data_dump *out)
{
	int i;

	table_summary(out, "objects", z_info->k_max);
	for (i = 0; i < z_info->k_max; ++i) {
		const struct object_kind *kind = &k_info[i];
		struct fields f;
		entry_start(out, &f, "objects", i);
		field_string(&f, "name", kind->name);
		field_string(&f, "text", kind->text);
		field_ref(&f, "base", kind->base, "object_bases",
			kind->base ? kind->base->tval : 0);
		/* write_book_kind() can realloc k_info after finish_parse_object() has
		 * linked it.  The non-null link's semantic successor is the following
		 * array entry; never dereference a possibly stale address. */
		field_ref(&f, "next", kind->next, "objects", i + 1);
		field_uint(&f, "kidx", kind->kidx);
#define KIND_INT(member) field_int(&f, #member, kind->member)
		KIND_INT(tval); KIND_INT(sval);
#undef KIND_INT
		field_random(&f, "pval", kind->pval);
		field_random(&f, "to_h", kind->to_h);
		field_random(&f, "to_d", kind->to_d);
		field_random(&f, "to_a", kind->to_a);
#define KIND_INT(member) field_int(&f, #member, kind->member)
		KIND_INT(ac); KIND_INT(dd); KIND_INT(ds); KIND_INT(weight);
		KIND_INT(cost);
#undef KIND_INT
		field_bits(&f, "flags", kind->flags, OF_SIZE);
		field_bits(&f, "kind_flags", kind->kind_flags, KF_SIZE);
		field_random_array(&f, "modifiers", kind->modifiers, OBJ_MOD_MAX);
		field_element_array(&f, "el_info", kind->el_info, ELEM_MAX);
		field_bool_array(&f, "brands", kind->brands, z_info->brand_max);
		field_bool_array(&f, "slays", kind->slays, z_info->slay_max);
		field_int_array(&f, "curses", kind->curses, z_info->curse_max);
#define KIND_INT(member) field_int(&f, #member, kind->member)
		KIND_INT(d_attr); KIND_INT(d_char); KIND_INT(alloc_prob);
		KIND_INT(alloc_min); KIND_INT(alloc_max); KIND_INT(level);
#undef KIND_INT
		field_ref(&f, "activation", kind->activation, "activations",
			kind->activation ? kind->activation->index : 0);
		field_effect(&f, "effect", kind->effect);
		field_int(&f, "power", kind->power);
		field_string(&f, "effect_msg", kind->effect_msg);
		field_string(&f, "vis_msg", kind->vis_msg);
		field_random(&f, "time", kind->time);
		field_random(&f, "charge", kind->charge);
		field_int(&f, "gen_mult_prob", kind->gen_mult_prob);
		field_random(&f, "stack_size", kind->stack_size);
		field_id_ref(&f, "flavor", kind->flavor, "flavors",
			kind->flavor ? (intmax_t)kind->flavor->fidx : 0);
		field_int(&f, "note_aware", kind->note_aware);
		field_int(&f, "note_unaware", kind->note_unaware);
		field_bool(&f, "aware", kind->aware);
		field_bool(&f, "tried", kind->tried);
		field_uint(&f, "ignore", kind->ignore);
		field_bool(&f, "everseen", kind->everseen);
		entry_end(out);
	}
}

static void dump_activations(struct data_dump *out)
{
	int i;

	table_summary(out, "activations", z_info->act_max);
	for (i = 0; i < z_info->act_max; ++i) {
		const struct activation *activation = &activations[i];
		struct fields f;
		entry_start(out, &f, "activations", i);
		field_ref(&f, "next", activation->next, "activations",
			activation->next ? activation->next->index : 0);
		field_string(&f, "name", activation->name);
		field_int(&f, "index", activation->index);
		field_bool(&f, "aim", activation->aim);
		field_int(&f, "level", activation->level);
		field_int(&f, "power", activation->power);
		field_effect(&f, "effect", activation->effect);
		field_string(&f, "message", activation->message);
		field_string(&f, "desc", activation->desc);
		entry_end(out);
	}
}

static void dump_artifacts(struct data_dump *out)
{
	int i;

	table_summary(out, "artifacts", z_info->a_max);
	for (i = 0; i < z_info->a_max; ++i) {
		const struct artifact *artifact = &a_info[i];
		struct fields f;
		entry_start(out, &f, "artifacts", i);
		field_string(&f, "name", artifact->name);
		field_string(&f, "text", artifact->text);
		field_uint(&f, "aidx", artifact->aidx);
		field_ref(&f, "next", artifact->next, "artifacts",
			artifact->next ? (intmax_t)artifact->next->aidx : 0);
#define ART_INT(member) field_int(&f, #member, artifact->member)
		ART_INT(tval); ART_INT(sval); ART_INT(to_h); ART_INT(to_d);
		ART_INT(to_a); ART_INT(ac); ART_INT(dd); ART_INT(ds);
		ART_INT(weight); ART_INT(cost);
#undef ART_INT
		field_bits(&f, "flags", artifact->flags, OF_SIZE);
		field_int_array(&f, "modifiers", artifact->modifiers, OBJ_MOD_MAX);
		field_element_array(&f, "el_info", artifact->el_info, ELEM_MAX);
		field_bool_array(&f, "brands", artifact->brands, z_info->brand_max);
		field_bool_array(&f, "slays", artifact->slays, z_info->slay_max);
		field_int_array(&f, "curses", artifact->curses, z_info->curse_max);
#define ART_INT(member) field_int(&f, #member, artifact->member)
		ART_INT(level); ART_INT(alloc_prob); ART_INT(alloc_min); ART_INT(alloc_max);
#undef ART_INT
		field_ref(&f, "activation", artifact->activation, "activations",
			artifact->activation ? artifact->activation->index : 0);
		field_string(&f, "alt_msg", artifact->alt_msg);
		field_random(&f, "time", artifact->time);
		entry_end(out);
	}

	table_summary(out, "artifact_upkeeps", z_info->a_max);
	for (i = 0; i < z_info->a_max; ++i) {
		const struct artifact_upkeep *upkeep = &aup_info[i];
		struct fields f;
		entry_start(out, &f, "artifact_upkeeps", i);
		field_uint(&f, "aidx", upkeep->aidx);
		field_bool(&f, "created", upkeep->created);
		field_bool(&f, "seen", upkeep->seen);
		field_bool(&f, "everseen", upkeep->everseen);
		entry_end(out);
	}
}

static void value_poss_items(struct data_dump *out, const struct poss_item *item)
{
	int index = 0;

	if (!item) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (item) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"kidx\":");
		json_uint(out, item->kidx);
		dump_printf(out, ",\"next\":");
		if (item->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, "}");
		item = item->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_egos(struct data_dump *out)
{
	int i;

	table_summary(out, "egos", z_info->e_max);
	for (i = 0; i < z_info->e_max; ++i) {
		const struct ego_item *ego = &e_info[i];
		struct fields f;
		entry_start(out, &f, "egos", i);
		field_ref(&f, "next", ego->next, "egos",
			ego->next ? (intmax_t)ego->next->eidx : 0);
		field_string(&f, "name", ego->name);
		field_string(&f, "text", ego->text);
		field_uint(&f, "eidx", ego->eidx);
		field_int(&f, "cost", ego->cost);
		field_bits(&f, "flags", ego->flags, OF_SIZE);
		field_bits(&f, "flags_off", ego->flags_off, OF_SIZE);
		field_bits(&f, "kind_flags", ego->kind_flags, KF_SIZE);
		field_random_array(&f, "modifiers", ego->modifiers, OBJ_MOD_MAX);
		field_int_array(&f, "min_modifiers", ego->min_modifiers, OBJ_MOD_MAX);
		field_element_array(&f, "el_info", ego->el_info, ELEM_MAX);
		field_bool_array(&f, "brands", ego->brands, z_info->brand_max);
		field_bool_array(&f, "slays", ego->slays, z_info->slay_max);
		field_int_array(&f, "curses", ego->curses, z_info->curse_max);
#define EGO_INT(member) field_int(&f, #member, ego->member)
		EGO_INT(rating); EGO_INT(alloc_prob); EGO_INT(alloc_min); EGO_INT(alloc_max);
#undef EGO_INT
		field_start(&f, "poss_items");
		value_poss_items(out, ego->poss_items);
		field_random(&f, "to_h", ego->to_h);
		field_random(&f, "to_d", ego->to_d);
		field_random(&f, "to_a", ego->to_a);
		field_int(&f, "min_to_h", ego->min_to_h);
		field_int(&f, "min_to_d", ego->min_to_d);
		field_int(&f, "min_to_a", ego->min_to_a);
		field_ref(&f, "activation", ego->activation, "activations",
			ego->activation ? ego->activation->index : 0);
		field_random(&f, "time", ego->time);
		field_bool(&f, "everseen", ego->everseen);
		entry_end(out);
	}
}

static void dump_flavor_records(struct data_dump *out)
{
	const struct flavor *flavor;
	int count = flavor_count();
	int index = 0;

	table_summary(out, "flavors", (size_t)count);
	for (flavor = flavors; flavor; flavor = flavor->next, ++index) {
		struct fields f;
		entry_start(out, &f, "flavors", index);
		field_string(&f, "text", flavor->text);
		field_id_ref(&f, "next", flavor->next, "flavors",
			flavor->next ? (intmax_t)flavor->next->fidx : 0);
		field_uint(&f, "fidx", flavor->fidx);
		field_uint(&f, "tval", flavor->tval);
		field_uint(&f, "sval", flavor->sval);
		field_uint(&f, "d_attr", flavor->d_attr);
		field_uint(&f, "d_char", (uint32_t)flavor->d_char);
		entry_end(out);
	}
}

static int world_count(void)
{
	const struct level *level;
	int count = 0;

	for (level = world; level; level = level->next) ++count;
	return count;
}

static void dump_world(struct data_dump *out)
{
	const struct level *level;
	int index = 0;

	table_summary(out, "world", (size_t)world_count());
	for (level = world; level; level = level->next, ++index) {
		struct fields f;
		entry_start(out, &f, "world", index);
		field_int(&f, "depth", level->depth);
		field_string(&f, "name", level->name);
		field_string(&f, "up", level->up);
		field_string(&f, "down", level->down);
		field_ref(&f, "next", level->next, "world", index + 1);
		entry_end(out);
	}
}

static void dump_projections(struct data_dump *out)
{
	int i;

	table_summary(out, "projections", z_info->projection_max);
	for (i = 0; i < z_info->projection_max; ++i) {
		const struct projection *projection = &projections[i];
		struct fields f;
		entry_start(out, &f, "projections", i);
		field_int(&f, "index", projection->index);
		field_string(&f, "name", projection->name);
		field_string(&f, "type", projection->type);
		field_string(&f, "desc", projection->desc);
		field_string(&f, "player_desc", projection->player_desc);
		field_string(&f, "blind_desc", projection->blind_desc);
		field_string(&f, "lash_desc", projection->lash_desc);
		field_int(&f, "numerator", projection->numerator);
		field_random(&f, "denominator", projection->denominator);
		field_int(&f, "divisor", projection->divisor);
		field_int(&f, "damage_cap", projection->damage_cap);
		field_int(&f, "msgt", projection->msgt);
		field_bool(&f, "obvious", projection->obvious);
		field_bool(&f, "wake", projection->wake);
		field_int(&f, "color", projection->color);
		field_stale_ref(&f, "next", projection->next, "projections");
		entry_end(out);
	}
}

static void dump_feature_records(struct data_dump *out)
{
	int i;

	table_summary(out, "features", FEAT_MAX);
	for (i = 0; i < FEAT_MAX; ++i) {
		const struct feature *feature = &f_info[i];
		struct fields f;
		entry_start(out, &f, "features", i);
		field_string(&f, "name", feature->name);
		field_string(&f, "desc", feature->desc);
		field_int(&f, "fidx", feature->fidx);
		field_ref(&f, "mimic", feature->mimic, "features",
			feature->mimic ? feature->mimic->fidx : 0);
		field_uint(&f, "priority", feature->priority);
		field_uint(&f, "shopnum", feature->shopnum);
		field_uint(&f, "dig", feature->dig);
		field_bits(&f, "flags", feature->flags, TF_SIZE);
		field_uint(&f, "d_attr", feature->d_attr);
		field_uint(&f, "d_char", (uint32_t)feature->d_char);
		field_string(&f, "walk_msg", feature->walk_msg);
		field_string(&f, "run_msg", feature->run_msg);
		field_string(&f, "hurt_msg", feature->hurt_msg);
		field_string(&f, "die_msg", feature->die_msg);
		field_string(&f, "confused_msg", feature->confused_msg);
		field_string(&f, "look_prefix", feature->look_prefix);
		field_string(&f, "look_in_preposition", feature->look_in_preposition);
		field_int(&f, "resist_flag", feature->resist_flag);
		entry_end(out);
	}
}

static void dump_traps(struct data_dump *out)
{
	int i;

	table_summary(out, "traps", z_info->trap_max);
	for (i = 0; i < z_info->trap_max; ++i) {
		const struct trap_kind *trap = &trap_info[i];
		struct fields f;
		entry_start(out, &f, "traps", i);
		field_string(&f, "name", trap->name);
		field_string(&f, "text", trap->text);
		field_string(&f, "desc", trap->desc);
		field_string(&f, "msg", trap->msg);
		field_string(&f, "msg_good", trap->msg_good);
		field_string(&f, "msg_bad", trap->msg_bad);
		field_string(&f, "msg_xtra", trap->msg_xtra);
		field_ref(&f, "next", trap->next, "traps",
			trap->next ? trap->next->tidx : 0);
		field_int(&f, "tidx", trap->tidx);
		field_uint(&f, "d_attr", trap->d_attr);
		field_uint(&f, "d_char", (uint32_t)trap->d_char);
		field_int(&f, "rarity", trap->rarity);
		field_int(&f, "min_depth", trap->min_depth);
		field_int(&f, "max_num", trap->max_num);
		field_random(&f, "power", trap->power);
		field_bits(&f, "flags", trap->flags, TRF_SIZE);
		field_bits(&f, "save_flags", trap->save_flags, OF_SIZE);
		field_effect(&f, "effect", trap->effect);
		field_effect(&f, "effect_xtra", trap->effect_xtra);
		entry_end(out);
	}
}

static void dump_object_properties(struct data_dump *out)
{
	int i;

	table_summary(out, "object_properties", z_info->property_max);
	for (i = 0; i < z_info->property_max; ++i) {
		const struct obj_property *property = &obj_properties[i];
		struct fields f;
		entry_start(out, &f, "object_properties", i);
		field_stale_ref(&f, "next", property->next, "object_properties");
		field_int(&f, "type", property->type);
		field_int(&f, "subtype", property->subtype);
		field_int(&f, "id_type", property->id_type);
		field_int(&f, "index", property->index);
		field_int(&f, "power", property->power);
		field_int(&f, "mult", property->mult);
		field_int_array(&f, "type_mult", property->type_mult, TV_MAX);
		field_string(&f, "name", property->name);
		field_string(&f, "adjective", property->adjective);
		field_string(&f, "neg_adj", property->neg_adj);
		field_string(&f, "msg", property->msg);
		field_string(&f, "desc", property->desc);
		entry_end(out);
	}
}

static int chest_trap_count(void)
{
	const struct chest_trap *trap;
	int count = 0;

	for (trap = chest_traps; trap; trap = trap->next) ++count;
	return count;
}

static void dump_chest_traps(struct data_dump *out)
{
	const struct chest_trap *trap;
	int index = 0;

	table_summary(out, "chest_traps", (size_t)chest_trap_count());
	for (trap = chest_traps; trap; trap = trap->next, ++index) {
		struct fields f;
		entry_start(out, &f, "chest_traps", index);
		field_ref(&f, "next", trap->next, "chest_traps", index + 1);
		field_string(&f, "name", trap->name);
		field_string(&f, "code", trap->code);
		field_int(&f, "level", trap->level);
		field_effect(&f, "effect", trap->effect);
		field_int(&f, "pval", trap->pval);
		field_bool(&f, "destroy", trap->destroy);
		field_bool(&f, "magic", trap->magic);
		field_string(&f, "msg", trap->msg);
		field_string(&f, "msg_death", trap->msg_death);
		entry_end(out);
	}
}

static void dump_quests(struct data_dump *out)
{
	int i;

	table_summary(out, "quests", z_info->quest_max);
	for (i = 0; i < z_info->quest_max; ++i) {
		const struct quest *quest = &quests[i];
		struct fields f;
		entry_start(out, &f, "quests", i);
		field_ref(&f, "next", quest->next, "quests",
			quest->next ? quest->next->index : 0);
		field_uint(&f, "index", quest->index);
		field_string(&f, "name", quest->name);
		field_uint(&f, "level", quest->level);
		field_ref(&f, "race", quest->race, "monsters",
			quest->race ? (intmax_t)quest->race->ridx : 0);
		field_int(&f, "cur_num", quest->cur_num);
		field_int(&f, "max_num", quest->max_num);
		entry_end(out);
	}
}

static void value_timed_failures(struct data_dump *out,
	const struct timed_failure *failure)
{
	int index = 0;

	if (!failure) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (failure) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (failure->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"code\":");
		json_int(out, failure->code);
		dump_printf(out, ",\"idx\":");
		json_int(out, failure->idx);
		dump_printf(out, "}");
		failure = failure->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_timed_grades(struct data_dump *out,
	const struct timed_grade *grade)
{
	int index = 0;

	if (!grade) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (grade) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"grade\":");
		json_int(out, grade->grade);
		dump_printf(out, ",\"color\":");
		json_uint(out, grade->color);
		dump_printf(out, ",\"max\":");
		json_int(out, grade->max);
		dump_printf(out, ",\"name\":");
		json_string(out, grade->name);
		dump_printf(out, ",\"up_msg\":");
		json_string(out, grade->up_msg);
		dump_printf(out, ",\"down_msg\":");
		json_string(out, grade->down_msg);
		dump_printf(out, ",\"next\":");
		if (grade->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, "}");
		grade = grade->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_timed_effects(struct data_dump *out)
{
	int i;

	table_summary(out, "timed_effects", TMD_MAX);
	for (i = 0; i < TMD_MAX; ++i) {
		const struct timed_effect_data *effect = &timed_effects[i];
		struct fields f;
		entry_start(out, &f, "timed_effects", i);
		field_string(&f, "name", effect->name);
		field_uint(&f, "flag_redraw", effect->flag_redraw);
		field_uint(&f, "flag_update", effect->flag_update);
		field_string(&f, "desc", effect->desc);
		field_string(&f, "on_end", effect->on_end);
		field_string(&f, "on_increase", effect->on_increase);
		field_string(&f, "on_decrease", effect->on_decrease);
		field_int(&f, "msgt", effect->msgt);
		field_start(&f, "fail");
		value_timed_failures(out, effect->fail);
		field_start(&f, "grade");
		value_timed_grades(out, effect->grade);
		field_effect(&f, "on_begin_effect", effect->on_begin_effect);
		field_effect(&f, "on_end_effect", effect->on_end_effect);
		field_uint(&f, "flags", effect->flags);
		field_int(&f, "lower_bound", effect->lower_bound);
		field_int(&f, "oflag_dup", effect->oflag_dup);
		field_bool(&f, "oflag_syn", effect->oflag_syn);
		field_int(&f, "temp_resist", effect->temp_resist);
		field_int(&f, "temp_brand", effect->temp_brand);
		field_int(&f, "temp_slay", effect->temp_slay);
		entry_end(out);
	}

	/* The food thresholds are parser-owned globals accompanying that table. */
	table_summary(out, "player_food_constants", 6);
#define FOOD_ENTRY(index, member) do { \
	struct fields f; \
	entry_start(out, &f, "player_food_constants", index); \
	field_string(&f, "name", #member); \
	field_int(&f, "value", member); \
	entry_end(out); \
} while (0)
	FOOD_ENTRY(0, PY_FOOD_MAX);
	FOOD_ENTRY(1, PY_FOOD_FULL);
	FOOD_ENTRY(2, PY_FOOD_HUNGRY);
	FOOD_ENTRY(3, PY_FOOD_WEAK);
	FOOD_ENTRY(4, PY_FOOD_FAINT);
	FOOD_ENTRY(5, PY_FOOD_STARVE);
#undef FOOD_ENTRY
}

static void value_blow_messages(struct data_dump *out,
	const struct blow_message *message)
{
	int index = 0;

	if (!message) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (message) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"act_msg\":");
		json_string(out, message->act_msg);
		dump_printf(out, ",\"next\":");
		if (message->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, "}");
		message = message->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_blow_methods(struct data_dump *out)
{
	int i;

	table_summary(out, "blow_methods", z_info->blow_methods_max);
	for (i = 0; i < z_info->blow_methods_max; ++i) {
		const struct blow_method *method = &blow_methods[i];
		struct fields f;
		entry_start(out, &f, "blow_methods", i);
		field_string(&f, "name", method->name);
		field_bool(&f, "cut", method->cut);
		field_bool(&f, "stun", method->stun);
		field_bool(&f, "miss", method->miss);
		field_bool(&f, "phys", method->phys);
		field_int(&f, "msgt", method->msgt);
		field_start(&f, "messages");
		value_blow_messages(out, method->messages);
		field_int(&f, "num_messages", method->num_messages);
		field_string(&f, "desc", method->desc);
		field_ref(&f, "next", method->next, "blow_methods",
			method->next ? (intmax_t)(method->next - blow_methods) : 0);
		entry_end(out);
	}
}

static void dump_blow_effects(struct data_dump *out)
{
	int i;

	table_summary(out, "blow_effects", z_info->blow_effects_max);
	for (i = 0; i < z_info->blow_effects_max; ++i) {
		const struct blow_effect *effect = &blow_effects[i];
		struct fields f;
		entry_start(out, &f, "blow_effects", i);
		field_string(&f, "name", effect->name);
		field_int(&f, "power", effect->power);
		field_int(&f, "eval", effect->eval);
		field_string(&f, "desc", effect->desc);
		field_uint(&f, "lore_attr", effect->lore_attr);
		field_uint(&f, "lore_attr_resist", effect->lore_attr_resist);
		field_uint(&f, "lore_attr_immune", effect->lore_attr_immune);
		field_string(&f, "effect_type", effect->effect_type);
		field_int(&f, "resist", effect->resist);
		field_int(&f, "lash_type", effect->lash_type);
		field_ref(&f, "next", effect->next, "blow_effects",
			effect->next ? (intmax_t)(effect->next - blow_effects) : 0);
		entry_end(out);
	}
}

static void dump_pain_messages(struct data_dump *out)
{
	int i;

	table_summary(out, "pain_messages", z_info->mp_max);
	for (i = 0; i < z_info->mp_max; ++i) {
		const struct monster_pain *pain = &pain_messages[i];
		struct fields f;
		entry_start(out, &f, "pain_messages", i);
		field_string_array(&f, "messages", pain->messages, 7);
		field_int(&f, "pain_idx", pain->pain_idx);
		field_ref(&f, "next", pain->next, "pain_messages",
			pain->next ? pain->next->pain_idx : 0);
		entry_end(out);
	}
}

static int monster_base_count(void)
{
	const struct monster_base *base;
	int count = 0;

	for (base = rb_info; base; base = base->next) ++count;
	return count;
}

static void dump_monster_bases(struct data_dump *out)
{
	const struct monster_base *base;
	int index = 0;

	table_summary(out, "monster_bases", (size_t)monster_base_count());
	for (base = rb_info; base; base = base->next, ++index) {
		struct fields f;
		entry_start(out, &f, "monster_bases", index);
		field_ref(&f, "next", base->next, "monster_bases", index + 1);
		field_string(&f, "name", base->name);
		field_string(&f, "text", base->text);
		field_bits(&f, "flags", base->flags, RF_SIZE);
		field_uint(&f, "d_char", (uint32_t)base->d_char);
		field_ref(&f, "pain", base->pain, "pain_messages",
			base->pain ? base->pain->pain_idx : 0);
		entry_end(out);
	}
}

static void value_monster_base_list(struct data_dump *out,
	const struct monster_base_list *item)
{
	int index = 0;

	if (!item) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (item) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_named_ref(&f, "base", item->base, "monster_bases",
			monster_base_index(item->base), item->base ? item->base->name : NULL);
		field_ref(&f, "next", item->next, "monster_base_list", index + 1);
		dump_printf(out, "}");
		item = item->next;
		++index;
	}
	dump_printf(out, "]");
}

static int summon_count(struct data_dump *out)
{
	int count = 0;

	/* summon_desc() is the pin's bounds-checked public enumerator.  Every
	 * record in the pinned summon.txt has a description. */
	while (count < 65535 && summon_desc(count)) ++count;
	if (count == 65535) out->ok = false;
	return count;
}

static void dump_summons(struct data_dump *out)
{
	int count = summon_count(out);
	int i;

	table_summary(out, "summons", (size_t)count);
	for (i = 0; i < count; ++i) {
		const struct summon *summon = &summons[i];
		struct fields f;
		entry_start(out, &f, "summons", i);
		field_ref(&f, "next", summon->next, "summons",
			summon->next ? (intmax_t)(summon->next - summons) : 0);
		field_string(&f, "name", summon->name);
		field_int(&f, "message_type", summon->message_type);
		field_bool(&f, "unique_allowed", summon->unique_allowed);
		field_start(&f, "bases");
		value_monster_base_list(out, summon->bases);
		field_int(&f, "race_flag", summon->race_flag);
		field_string(&f, "fallback_name", summon->fallback_name);
		field_int(&f, "fallback", summon->fallback);
		field_string(&f, "desc", summon->desc);
		entry_end(out);
	}
}

static int monster_spell_count(void)
{
	const struct monster_spell *spell;
	int count = 0;

	for (spell = monster_spells; spell; spell = spell->next) ++count;
	return count;
}

static void value_monster_spell_levels(struct data_dump *out,
	const struct monster_spell_level *level)
{
	int index = 0;

	if (!level) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (level) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (level->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"power\":");
		json_int(out, level->power);
		dump_printf(out, ",\"lore_desc\":");
		json_string(out, level->lore_desc);
		dump_printf(out, ",\"lore_attr\":");
		json_uint(out, level->lore_attr);
		dump_printf(out, ",\"lore_attr_resist\":");
		json_uint(out, level->lore_attr_resist);
		dump_printf(out, ",\"lore_attr_immune\":");
		json_uint(out, level->lore_attr_immune);
		dump_printf(out, ",\"message\":");
		json_string(out, level->message);
		dump_printf(out, ",\"blind_message\":");
		json_string(out, level->blind_message);
		dump_printf(out, ",\"miss_message\":");
		json_string(out, level->miss_message);
		dump_printf(out, ",\"save_message\":");
		json_string(out, level->save_message);
		dump_printf(out, "}");
		level = level->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_monster_spells(struct data_dump *out)
{
	const struct monster_spell *spell;
	int index = 0;

	table_summary(out, "monster_spells", (size_t)monster_spell_count());
	for (spell = monster_spells; spell; spell = spell->next, ++index) {
		struct fields f;
		entry_start(out, &f, "monster_spells", index);
		field_ref(&f, "next", spell->next, "monster_spells", index + 1);
		field_uint(&f, "index", spell->index);
		field_int(&f, "msgt", spell->msgt);
		field_int(&f, "hit", spell->hit);
		field_effect(&f, "effect", spell->effect);
		field_start(&f, "level");
		value_monster_spell_levels(out, spell->level);
		entry_end(out);
	}
}

static void value_monster_blows(struct data_dump *out,
	const struct monster_blow *blow, size_t count)
{
	size_t i;

	if (!blow) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		struct fields f;
		if (i) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", blow[i].next, "monster_blows",
			blow[i].next ? (intmax_t)(i + 1) : 0);
		field_ref(&f, "method", blow[i].method, "blow_methods",
			blow[i].method ? (intmax_t)(blow[i].method - blow_methods) : 0);
		field_ref(&f, "effect", blow[i].effect, "blow_effects",
			blow[i].effect ? (intmax_t)(blow[i].effect - blow_effects) : 0);
		field_random(&f, "dice", blow[i].dice);
		field_int(&f, "times_seen", blow[i].times_seen);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void value_monster_altmessages(struct data_dump *out,
	const struct monster_altmsg *message)
{
	int index = 0;

	if (!message) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (message) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (message->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"message\":");
		json_string(out, message->message);
		dump_printf(out, ",\"msg_type\":");
		json_int(out, message->msg_type);
		dump_printf(out, ",\"index\":");
		json_uint(out, message->index);
		dump_printf(out, "}");
		message = message->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_monster_drops(struct data_dump *out,
	const struct monster_drop *drop)
{
	int index = 0;

	if (!drop) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (drop) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", drop->next, "monster_drops", index + 1);
		field_ref(&f, "kind", drop->kind, "objects",
			drop->kind ? (intmax_t)drop->kind->kidx : 0);
		field_uint(&f, "tval", drop->tval);
		field_uint(&f, "percent_chance", drop->percent_chance);
		field_uint(&f, "min", drop->min);
		field_uint(&f, "max", drop->max);
		dump_printf(out, "}");
		drop = drop->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_monster_friends(struct data_dump *out,
	const struct monster_friends *friend_info)
{
	int index = 0;

	if (!friend_info) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (friend_info) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", friend_info->next, "monster_friends", index + 1);
		field_freed_string(&f, "name", friend_info->name);
		field_ref(&f, "race", friend_info->race, "monsters",
			friend_info->race ? (intmax_t)friend_info->race->ridx : 0);
		field_int(&f, "role", friend_info->role);
		field_uint(&f, "percent_chance", friend_info->percent_chance);
		field_uint(&f, "number_dice", friend_info->number_dice);
		field_uint(&f, "number_side", friend_info->number_side);
		dump_printf(out, "}");
		friend_info = friend_info->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_monster_friends_base(struct data_dump *out,
	const struct monster_friends_base *friend_info)
{
	int index = 0;

	if (!friend_info) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (friend_info) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", friend_info->next, "monster_friends_bases", index + 1);
		field_named_ref(&f, "base", friend_info->base, "monster_bases",
			monster_base_index(friend_info->base),
			friend_info->base ? friend_info->base->name : NULL);
		field_int(&f, "role", friend_info->role);
		field_uint(&f, "percent_chance", friend_info->percent_chance);
		field_uint(&f, "number_dice", friend_info->number_dice);
		field_uint(&f, "number_side", friend_info->number_side);
		dump_printf(out, "}");
		friend_info = friend_info->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_monster_mimics(struct data_dump *out,
	const struct monster_mimic *mimic)
{
	int index = 0;

	if (!mimic) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (mimic) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", mimic->next, "monster_mimics", index + 1);
		field_ref(&f, "kind", mimic->kind, "objects",
			mimic->kind ? (intmax_t)mimic->kind->kidx : 0);
		dump_printf(out, "}");
		mimic = mimic->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_monster_shapes(struct data_dump *out,
	const struct monster_shape *shape)
{
	int index = 0;

	if (!shape) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (shape) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", shape->next, "monster_shapes", index + 1);
		field_string(&f, "name", shape->name);
		field_ref(&f, "race", shape->race, "monsters",
			shape->race ? (intmax_t)shape->race->ridx : 0);
		field_named_ref(&f, "base", shape->base, "monster_bases",
			monster_base_index(shape->base), shape->base ? shape->base->name : NULL);
		dump_printf(out, "}");
		shape = shape->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_monster_races(struct data_dump *out)
{
	int i;

	table_summary(out, "monsters", z_info->r_max);
	for (i = 0; i < z_info->r_max; ++i) {
		const struct monster_race *race = &r_info[i];
		struct fields f;
		entry_start(out, &f, "monsters", i);
		field_ref(&f, "next", race->next, "monsters",
			race->next ? (intmax_t)race->next->ridx : 0);
		field_uint(&f, "ridx", race->ridx);
		field_string(&f, "name", race->name);
		field_string(&f, "text", race->text);
		field_string(&f, "plural", race->plural);
		field_named_ref(&f, "base", race->base, "monster_bases",
			monster_base_index(race->base), race->base ? race->base->name : NULL);
#define RACE_INT(member) field_int(&f, #member, race->member)
		RACE_INT(avg_hp); RACE_INT(ac); RACE_INT(sleep); RACE_INT(hearing);
		RACE_INT(smell); RACE_INT(speed); RACE_INT(light); RACE_INT(mexp);
		RACE_INT(freq_innate); RACE_INT(freq_spell); RACE_INT(spell_power);
#undef RACE_INT
		field_bits(&f, "flags", race->flags, RF_SIZE);
		field_bits(&f, "spell_flags", race->spell_flags, RSF_SIZE);
		field_start(&f, "blow");
		value_monster_blows(out, race->blow, z_info->mon_blows_max);
		field_int(&f, "level", race->level);
		field_int(&f, "rarity", race->rarity);
		field_uint(&f, "d_attr", race->d_attr);
		field_uint(&f, "d_char", (uint32_t)race->d_char);
		field_uint(&f, "max_num", race->max_num);
		field_int(&f, "cur_num", race->cur_num);
		field_start(&f, "spell_msgs");
		value_monster_altmessages(out, race->spell_msgs);
		field_start(&f, "drops");
		value_monster_drops(out, race->drops);
		field_start(&f, "friends");
		value_monster_friends(out, race->friends);
		field_start(&f, "friends_base");
		value_monster_friends_base(out, race->friends_base);
		field_start(&f, "mimic_kinds");
		value_monster_mimics(out, race->mimic_kinds);
		field_start(&f, "shapes");
		value_monster_shapes(out, race->shapes);
		field_int(&f, "num_shapes", race->num_shapes);
		entry_end(out);
	}
}

static void value_pit_bases(struct data_dump *out,
	const struct pit_monster_profile *base)
{
	int index = 0;

	if (!base) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (base) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", base->next, "pit_monster_profiles", index + 1);
		field_named_ref(&f, "base", base->base, "monster_bases",
			monster_base_index(base->base), base->base ? base->base->name : NULL);
		dump_printf(out, "}");
		base = base->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_pit_colors(struct data_dump *out,
	const struct pit_color_profile *color)
{
	int index = 0;

	if (!color) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (color) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (color->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"color\":");
		json_uint(out, color->color);
		dump_printf(out, "}");
		color = color->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_pit_forbidden(struct data_dump *out,
	const struct pit_forbidden_monster *monster)
{
	int index = 0;

	if (!monster) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (monster) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", monster->next, "pit_forbidden_monsters", index + 1);
		field_ref(&f, "race", monster->race, "monsters",
			monster->race ? (intmax_t)monster->race->ridx : 0);
		dump_printf(out, "}");
		monster = monster->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_pits(struct data_dump *out)
{
	int i;

	table_summary(out, "pits", z_info->pit_max);
	for (i = 0; i < z_info->pit_max; ++i) {
		const struct pit_profile *pit = &pit_info[i];
		struct fields f;
		entry_start(out, &f, "pits", i);
		field_ref(&f, "next", pit->next, "pits",
			pit->next ? pit->next->pit_idx : 0);
		field_int(&f, "pit_idx", pit->pit_idx);
		field_string(&f, "name", pit->name);
		field_int(&f, "room_type", pit->room_type);
		field_int(&f, "ave", pit->ave);
		field_int(&f, "rarity", pit->rarity);
		field_int(&f, "obj_rarity", pit->obj_rarity);
		field_bits(&f, "flags", pit->flags, RF_SIZE);
		field_bits(&f, "forbidden_flags", pit->forbidden_flags, RF_SIZE);
		field_int(&f, "freq_innate", pit->freq_innate);
		field_bits(&f, "spell_flags", pit->spell_flags, RSF_SIZE);
		field_bits(&f, "forbidden_spell_flags", pit->forbidden_spell_flags,
			RSF_SIZE);
		field_start(&f, "bases");
		value_pit_bases(out, pit->bases);
		field_start(&f, "colors");
		value_pit_colors(out, pit->colors);
		field_start(&f, "forbidden_monsters");
		value_pit_forbidden(out, pit->forbidden_monsters);
		entry_end(out);
	}
}

static void dump_monster_lore(struct data_dump *out)
{
	int i;

	table_summary(out, "lore", z_info->r_max);
	for (i = 0; i < z_info->r_max; ++i) {
		const monster_lore *lore = &l_list[i];
		struct fields f;
		entry_start(out, &f, "lore", i);
#define LORE_INT(member) field_int(&f, #member, lore->member)
		LORE_INT(ridx); LORE_INT(sights); LORE_INT(deaths); LORE_INT(pkills);
		LORE_INT(thefts); LORE_INT(tkills); LORE_INT(wake); LORE_INT(ignore);
		LORE_INT(drop_gold); LORE_INT(drop_item); LORE_INT(cast_innate);
		LORE_INT(cast_spell);
#undef LORE_INT
		field_start(&f, "blows");
		value_monster_blows(out, lore->blows, z_info->mon_blows_max);
		field_bits(&f, "flags", lore->flags, RF_SIZE);
		field_bits(&f, "spell_flags", lore->spell_flags, RSF_SIZE);
		field_start(&f, "drops");
		value_monster_drops(out, lore->drops);
		field_start(&f, "friends");
		value_monster_friends(out, lore->friends);
		field_start(&f, "friends_base");
		value_monster_friends_base(out, lore->friends_base);
		field_start(&f, "mimic_kinds");
		value_monster_mimics(out, lore->mimic_kinds);
		field_bool(&f, "all_known", lore->all_known);
		field_bool_array(&f, "blow_known", lore->blow_known,
			z_info->mon_blows_max);
		field_bool(&f, "armour_known", lore->armour_known);
		field_bool(&f, "drop_known", lore->drop_known);
		field_bool(&f, "sleep_known", lore->sleep_known);
		field_bool(&f, "spell_freq_known", lore->spell_freq_known);
		field_bool(&f, "innate_freq_known", lore->innate_freq_known);
		entry_end(out);
	}
}

static int player_body_count(void)
{
	const struct player_body *body;
	int count = 0;

	for (body = bodies; body; body = body->next) ++count;
	return count;
}

static void value_equip_slots(struct data_dump *out,
	const struct equip_slot *slot)
{
	int index = 0;

	if (!slot) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (slot) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", slot->next, "equip_slot", index + 1);
		field_uint(&f, "type", slot->type);
		field_string(&f, "name", slot->name);
		field_ref(&f, "obj", slot->obj, "object", slot->obj ? slot->obj->oidx : 0);
		dump_printf(out, "}");
		slot = slot->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_player_bodies(struct data_dump *out)
{
	const struct player_body *body;
	int index = 0;

	table_summary(out, "bodies", (size_t)player_body_count());
	for (body = bodies; body; body = body->next, ++index) {
		struct fields f;
		entry_start(out, &f, "bodies", index);
		field_ref(&f, "next", body->next, "bodies", index + 1);
		field_string(&f, "name", body->name);
		field_uint(&f, "count", body->count);
		field_start(&f, "slots");
		value_equip_slots(out, body->slots);
		entry_end(out);
	}
}

static int player_race_count(void)
{
	const struct player_race *race;
	int count = 0;

	for (race = races; race; race = race->next) ++count;
	return count;
}

static void dump_player_races(struct data_dump *out)
{
	const struct player_race *race;
	int index = 0;

	table_summary(out, "player_races", (size_t)player_race_count());
	for (race = races; race; race = race->next, ++index) {
		struct fields f;
		entry_start(out, &f, "player_races", index);
		field_id_ref(&f, "next", race->next, "player_races",
			race->next ? (intmax_t)race->next->ridx : 0);
		field_string(&f, "name", race->name);
		field_uint(&f, "ridx", race->ridx);
#define PRACE_INT(member) field_int(&f, #member, race->member)
		PRACE_INT(r_mhp); PRACE_INT(r_exp); PRACE_INT(b_age); PRACE_INT(m_age);
		PRACE_INT(base_hgt); PRACE_INT(mod_hgt); PRACE_INT(base_wgt);
		PRACE_INT(mod_wgt); PRACE_INT(infra); PRACE_INT(body);
#undef PRACE_INT
		field_int_array(&f, "r_adj", race->r_adj, STAT_MAX);
		field_int_array(&f, "r_skills", race->r_skills, SKILL_MAX);
		field_bits(&f, "flags", race->flags, OF_SIZE);
		field_bits(&f, "pflags", race->pflags, PF_SIZE);
		field_id_ref(&f, "history", race->history, "history_charts",
			race->history ? (intmax_t)race->history->idx : 0);
		field_element_array(&f, "el_info", race->el_info, ELEM_MAX);
		entry_end(out);
	}
}

static void value_player_blows(struct data_dump *out,
	const struct player_blow *blow)
{
	int index = 0;

	if (!blow) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (blow) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (blow->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"name\":");
		json_string(out, blow->name);
		dump_printf(out, "}");
		blow = blow->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_player_shapes(struct data_dump *out)
{
	const struct player_shape *shape;
	int index = 0;

	table_summary(out, "shapes", z_info->shape_max);
	for (shape = shapes; shape; shape = shape->next, ++index) {
		struct fields f;
		entry_start(out, &f, "shapes", index);
		field_id_ref(&f, "next", shape->next, "shapes",
			shape->next ? shape->next->sidx : 0);
		field_string(&f, "name", shape->name);
		field_int(&f, "sidx", shape->sidx);
		field_int(&f, "to_a", shape->to_a);
		field_int(&f, "to_h", shape->to_h);
		field_int(&f, "to_d", shape->to_d);
		field_int_array(&f, "skills", shape->skills, SKILL_MAX);
		field_bits(&f, "flags", shape->flags, OF_SIZE);
		field_bits(&f, "pflags", shape->pflags, PF_SIZE);
		field_int_array(&f, "modifiers", shape->modifiers, OBJ_MOD_MAX);
		field_element_array(&f, "el_info", shape->el_info, ELEM_MAX);
		field_effect(&f, "effect", shape->effect);
		field_start(&f, "blows");
		value_player_blows(out, shape->blows);
		field_int(&f, "num_blows", shape->num_blows);
		entry_end(out);
	}
}

static int realm_count(void)
{
	const struct magic_realm *realm;
	int count = 0;

	for (realm = realms; realm; realm = realm->next) ++count;
	return count;
}

static void dump_realms(struct data_dump *out)
{
	const struct magic_realm *realm;
	int index = 0;

	table_summary(out, "realms", (size_t)realm_count());
	for (realm = realms; realm; realm = realm->next, ++index) {
		struct fields f;
		entry_start(out, &f, "realms", index);
		field_ref(&f, "next", realm->next, "realms", index + 1);
		field_string(&f, "code", realm->code);
		field_string(&f, "name", realm->name);
		field_int(&f, "stat", realm->stat);
		field_string(&f, "verb", realm->verb);
		field_string(&f, "spell_noun", realm->spell_noun);
		field_string(&f, "book_noun", realm->book_noun);
		entry_end(out);
	}
}

static int player_ability_count(void)
{
	const struct player_ability *ability;
	int count = 0;

	for (ability = player_abilities; ability; ability = ability->next) ++count;
	return count;
}

static void dump_player_abilities(struct data_dump *out)
{
	const struct player_ability *ability;
	int index = 0;

	table_summary(out, "player_properties", (size_t)player_ability_count());
	for (ability = player_abilities; ability; ability = ability->next, ++index) {
		struct fields f;
		entry_start(out, &f, "player_properties", index);
		field_ref(&f, "next", ability->next, "player_properties", index + 1);
		field_uint(&f, "index", ability->index);
		field_string(&f, "type", ability->type);
		field_string(&f, "name", ability->name);
		field_string(&f, "desc", ability->desc);
		field_int(&f, "group", ability->group);
		field_int(&f, "value", ability->value);
		entry_end(out);
	}
}

static void field_zero_terminated_ints(struct fields *fields, const char *name,
	const int *values)
{
	size_t count = 0;

	if (values) {
		while (count < 1024 && values[count]) ++count;
		if (count < 1024) ++count; /* Include the explicit terminator. */
		else fields->out->ok = false;
	}
	field_int_array(fields, name, values, count);
}

static void value_start_items(struct data_dump *out, const struct start_item *item)
{
	int index = 0;

	if (!item) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (item) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_int(&f, "tval", item->tval);
		field_int(&f, "sval", item->sval);
		field_int(&f, "min", item->min);
		field_int(&f, "max", item->max);
		field_zero_terminated_ints(&f, "eopts", item->eopts);
		field_ref(&f, "next", item->next, "start_item", index + 1);
		dump_printf(out, "}");
		item = item->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_class_spells(struct data_dump *out,
	const struct class_spell *spell, int count)
{
	int i;

	if (!spell) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		struct fields f;
		if (i) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_string(&f, "name", spell[i].name);
		field_string(&f, "text", spell[i].text);
		field_effect(&f, "effect", spell[i].effect);
		field_ref(&f, "realm", spell[i].realm, "realms",
			magic_realm_index(spell[i].realm));
		field_int(&f, "sidx", spell[i].sidx);
		field_int(&f, "bidx", spell[i].bidx);
		field_int(&f, "slevel", spell[i].slevel);
		field_int(&f, "smana", spell[i].smana);
		field_int(&f, "sfail", spell[i].sfail);
		field_int(&f, "sexp", spell[i].sexp);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void value_class_books(struct data_dump *out,
	const struct class_book *book, int count)
{
	int i;

	if (!book) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		struct fields f;
		if (i) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_int(&f, "tval", book[i].tval);
		field_int(&f, "sval", book[i].sval);
		field_bool(&f, "dungeon", book[i].dungeon);
		field_int(&f, "num_spells", book[i].num_spells);
		field_ref(&f, "realm", book[i].realm, "realms",
			magic_realm_index(book[i].realm));
		field_start(&f, "spells");
		value_class_spells(out, book[i].spells, book[i].num_spells);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static int player_class_count(void)
{
	const struct player_class *class;
	int count = 0;

	for (class = classes; class; class = class->next) ++count;
	return count;
}

static void dump_player_classes(struct data_dump *out)
{
	const struct player_class *class;
	int index = 0;

	table_summary(out, "player_classes", (size_t)player_class_count());
	for (class = classes; class; class = class->next, ++index) {
		struct fields f;
		entry_start(out, &f, "player_classes", index);
		field_id_ref(&f, "next", class->next, "player_classes",
			class->next ? (intmax_t)class->next->cidx : 0);
		field_string(&f, "name", class->name);
		field_uint(&f, "cidx", class->cidx);
		field_string_array(&f, "title", class->title, 10);
		field_int_array(&f, "c_adj", class->c_adj, STAT_MAX);
		field_int_array(&f, "c_skills", class->c_skills, SKILL_MAX);
		field_int_array(&f, "x_skills", class->x_skills, SKILL_MAX);
		field_int(&f, "c_mhp", class->c_mhp);
		field_int(&f, "c_exp", class->c_exp);
		field_bits(&f, "flags", class->flags, OF_SIZE);
		field_bits(&f, "pflags", class->pflags, PF_SIZE);
		field_int(&f, "max_attacks", class->max_attacks);
		field_int(&f, "min_weight", class->min_weight);
		field_int(&f, "att_multiply", class->att_multiply);
		field_start(&f, "start_items");
		value_start_items(out, class->start_items);
		field_start(&f, "magic");
		dump_printf(out, "{\"spell_first\":");
		json_int(out, class->magic.spell_first);
		dump_printf(out, ",\"spell_weight\":");
		json_int(out, class->magic.spell_weight);
		dump_printf(out, ",\"num_books\":");
		json_int(out, class->magic.num_books);
		dump_printf(out, ",\"books\":");
		value_class_books(out, class->magic.books, class->magic.num_books);
		dump_printf(out, ",\"total_spells\":");
		json_int(out, class->magic.total_spells);
		dump_printf(out, "}");
		entry_end(out);
	}
}

struct history_set {
	const struct history_chart **items;
	size_t count;
	size_t allocated;
};

static bool history_set_contains(const struct history_set *set,
	const struct history_chart *chart)
{
	size_t i;

	for (i = 0; i < set->count; ++i)
		if (set->items[i] == chart) return true;
	return false;
}

static void history_set_add(struct data_dump *out, struct history_set *set,
	const struct history_chart *chart)
{
	const struct history_entry *entry;

	if (!chart || !out->ok || history_set_contains(set, chart)) return;
	if (set->count == set->allocated) {
		size_t new_size = set->allocated ? set->allocated * 2 : 32;
		const struct history_chart **new_items = realloc(set->items,
			new_size * sizeof(*new_items));
		if (!new_items) {
			out->ok = false;
			return;
		}
		set->items = new_items;
		set->allocated = new_size;
	}
	set->items[set->count++] = chart;

	/* Race roots expose the global linked list from several positions; the
	 * successor edges expose charts outside those suffixes.  Together these
	 * reach every chart referenced by the initialized game data. */
	history_set_add(out, set, chart->next);
	for (entry = chart->entries; entry; entry = entry->next)
		history_set_add(out, set, entry->succ);
}

static void value_history_entries(struct data_dump *out,
	const struct history_entry *entry)
{
	int index = 0;

	if (!entry) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (entry) {
		struct fields f;
		if (index) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", entry->next, "history_entries", index + 1);
		field_id_ref(&f, "succ", entry->succ, "history_charts",
			entry->succ ? (intmax_t)entry->succ->idx : 0);
		field_int(&f, "isucc", entry->isucc);
		field_int(&f, "roll", entry->roll);
		field_string(&f, "text", entry->text);
		dump_printf(out, "}");
		entry = entry->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_histories(struct data_dump *out)
{
	struct history_set set;
	const struct player_race *race;
	size_t i, j;

	set.items = NULL;
	set.count = 0;
	set.allocated = 0;
	for (race = races; race; race = race->next)
		history_set_add(out, &set, race->history);

	/* Canonical chart order is the data-file identity, not allocation order. */
	for (i = 1; i < set.count; ++i) {
		const struct history_chart *chart = set.items[i];
		j = i;
		while (j && set.items[j - 1]->idx > chart->idx) {
			set.items[j] = set.items[j - 1];
			--j;
		}
		set.items[j] = chart;
	}

	table_summary(out, "history_charts", set.count);
	for (i = 0; i < set.count; ++i) {
		const struct history_chart *chart = set.items[i];
		struct fields f;
		entry_start(out, &f, "history_charts", (intmax_t)i);
		field_id_ref(&f, "next", chart->next, "history_charts",
			chart->next ? (intmax_t)chart->next->idx : 0);
		field_start(&f, "entries");
		value_history_entries(out, chart->entries);
		field_uint(&f, "idx", chart->idx);
		entry_end(out);
	}
	free(set.items);
}

static void value_owners(struct data_dump *out, const struct owner *owner)
{
	int index = 0;

	if (!owner) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (owner) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"oidx\":");
		json_uint(out, owner->oidx);
		dump_printf(out, ",\"next\":");
		if (owner->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"name\":");
		json_string(out, owner->name);
		dump_printf(out, ",\"max_cost\":");
		json_int(out, owner->max_cost);
		dump_printf(out, "}");
		owner = owner->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_object_list(struct data_dump *out, const struct object *object)
{
	int index = 0;

	if (!object) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (object) {
		if (index) dump_printf(out, ",");
		value_object(out, object);
		object = object->next;
		++index;
	}
	dump_printf(out, "]");
}

static void value_kind_refs(struct data_dump *out,
	struct object_kind *const *kinds, size_t count)
{
	size_t i;

	if (!kinds) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(out, ",");
		if (!kinds[i]) {
			dump_printf(out, "null");
		} else {
			dump_printf(out, "{\"table\":\"object_kind\",\"index\":");
			json_uint(out, kinds[i]->kidx);
			dump_printf(out, "}");
		}
	}
	dump_printf(out, "]");
}

static void value_object_buys(struct data_dump *out, const struct object_buy *buy)
{
	int index = 0;

	if (!buy) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	while (buy) {
		if (index) dump_printf(out, ",");
		dump_printf(out, "{\"next\":");
		if (buy->next) json_int(out, index + 1); else dump_printf(out, "null");
		dump_printf(out, ",\"tval\":");
		json_uint(out, buy->tval);
		dump_printf(out, ",\"flag\":");
		json_uint(out, buy->flag);
		dump_printf(out, "}");
		buy = buy->next;
		++index;
	}
	dump_printf(out, "]");
}

static void dump_stores(struct data_dump *out)
{
	int i;

	table_summary(out, "stores", z_info->store_max);
	for (i = 0; i < z_info->store_max; ++i) {
		const struct store *store = &stores[i];
		struct fields f;
		entry_start(out, &f, "stores", i);
		field_start(&f, "owners");
		value_owners(out, store->owners);
		field_start(&f, "owner");
		if (!store->owner) {
			dump_printf(out, "null");
		} else {
			dump_printf(out, "{\"table\":\"owner\",\"store\":%d,\"index\":", i);
			json_uint(out, store->owner->oidx);
			dump_printf(out, "}");
		}
		field_int(&f, "feat", store->feat);
		field_uint(&f, "stock_num", store->stock_num);
		field_int(&f, "stock_size", store->stock_size);
		field_start(&f, "stock");
		value_object_list(out, store->stock);
		field_start(&f, "stock_k");
		value_object_list(out, store->stock_k);
		field_uint(&f, "always_size", store->always_size);
		field_uint(&f, "always_num", store->always_num);
		field_start(&f, "always_table");
		value_kind_refs(out, store->always_table, store->always_num);
		field_uint(&f, "normal_size", store->normal_size);
		field_uint(&f, "normal_num", store->normal_num);
		field_start(&f, "normal_table");
		value_kind_refs(out, store->normal_table, store->normal_num);
		field_start(&f, "buy");
		value_object_buys(out, store->buy);
		field_int(&f, "turnover", store->turnover);
		field_int(&f, "normal_stock_min", store->normal_stock_min);
		field_int(&f, "normal_stock_max", store->normal_stock_max);
		entry_end(out);
	}
}

static int vault_count(void)
{
	const struct vault *vault;
	int count = 0;

	for (vault = vaults; vault; vault = vault->next) ++count;
	return count;
}

static void dump_vaults(struct data_dump *out)
{
	const struct vault *vault;
	int index = 0;

	table_summary(out, "vaults", (size_t)vault_count());
	for (vault = vaults; vault; vault = vault->next, ++index) {
		struct fields f;
		entry_start(out, &f, "vaults", index);
		field_ref(&f, "next", vault->next, "vaults", index + 1);
		field_string(&f, "name", vault->name);
		field_string(&f, "text", vault->text);
		field_string(&f, "typ", vault->typ);
		field_bits(&f, "flags", vault->flags, ROOMF_SIZE);
		field_uint(&f, "rat", vault->rat);
		field_uint(&f, "hgt", vault->hgt);
		field_uint(&f, "wid", vault->wid);
		field_uint(&f, "min_lev", vault->min_lev);
		field_uint(&f, "max_lev", vault->max_lev);
		entry_end(out);
	}
}

static int room_template_count(void)
{
	const struct room_template *room;
	int count = 0;

	for (room = room_templates; room; room = room->next) ++count;
	return count;
}

static void dump_room_templates(struct data_dump *out)
{
	const struct room_template *room;
	int index = 0;

	table_summary(out, "room_templates", (size_t)room_template_count());
	for (room = room_templates; room; room = room->next, ++index) {
		struct fields f;
		entry_start(out, &f, "room_templates", index);
		field_ref(&f, "next", room->next, "room_templates", index + 1);
		field_string(&f, "name", room->name);
		field_string(&f, "text", room->text);
		field_bits(&f, "flags", room->flags, ROOMF_SIZE);
		field_uint(&f, "typ", room->typ);
		field_uint(&f, "rat", room->rat);
		field_uint(&f, "hgt", room->hgt);
		field_uint(&f, "wid", room->wid);
		field_uint(&f, "dor", room->dor);
		field_uint(&f, "tval", room->tval);
		entry_end(out);
	}
}

static int hint_count(void)
{
	const struct hint *hint;
	int count = 0;

	for (hint = hints; hint; hint = hint->next) ++count;
	return count;
}

static void dump_hints(struct data_dump *out)
{
	const struct hint *hint;
	int index = 0;

	table_summary(out, "hints", (size_t)hint_count());
	for (hint = hints; hint; hint = hint->next, ++index) {
		struct fields f;
		entry_start(out, &f, "hints", index);
		field_string(&f, "hint", hint->hint);
		field_ref(&f, "next", hint->next, "hints", index + 1);
		entry_end(out);
	}
}

static void dump_names(struct data_dump *out)
{
	int section;

	table_summary(out, "name_sections", RANDNAME_NUM_TYPES - 1);
	for (section = 1; section < RANDNAME_NUM_TYPES; ++section) {
		struct fields f;
		entry_start(out, &f, "name_sections", section - 1);
		field_int(&f, "name_type", section);
		field_start(&f, "words");
		if (!name_sections || !name_sections[section]) {
			dump_printf(out, "null");
		} else {
			size_t i;
			dump_printf(out, "[");
			for (i = 0; name_sections[section][i]; ++i) {
				if (i) dump_printf(out, ",");
				json_string(out, name_sections[section][i]);
			}
			dump_printf(out, "]");
		}
		entry_end(out);
	}
}

static void dump_runes(struct data_dump *out)
{
	int count = max_runes();
	int i;

	table_summary(out, "runes", (size_t)count);
	for (i = 0; i < count; ++i) {
		struct fields f;
		entry_start(out, &f, "runes", i);
		field_int(&f, "variety", rune_variety((size_t)i));
		field_int(&f, "index", i);
		field_int(&f, "note", rune_note((size_t)i));
		field_string(&f, "name", rune_name((size_t)i));
		entry_end(out);
	}
}

static void dump_special_kind_refs(struct data_dump *out)
{
	static const char *const names[] = {
		"unknown_item_kind", "unknown_gold_kind", "pile_kind", "curse_object_kind"
	};
	const struct object_kind *values[4];
	int i;

	values[0] = unknown_item_kind;
	values[1] = unknown_gold_kind;
	values[2] = pile_kind;
	values[3] = curse_object_kind;
	table_summary(out, "object_kind_singletons", 4);
	for (i = 0; i < 4; ++i) {
		struct fields f;
		entry_start(out, &f, "object_kind_singletons", i);
		field_string(&f, "name", names[i]);
		field_ref(&f, "value", values[i], "objects",
			values[i] ? (intmax_t)values[i]->kidx : 0);
		entry_end(out);
	}

	table_summary(out, "monster_base_singletons", 2);
#define BASE_SINGLETON(index, member) do { \
	struct fields f; \
	entry_start(out, &f, "monster_base_singletons", index); \
	field_string(&f, "name", #member); \
	field_named_ref(&f, "value", member, "monster_bases", \
		monster_base_index(member), member ? member->name : NULL); \
	entry_end(out); \
} while (0)
	BASE_SINGLETON(0, kin_base);
	BASE_SINGLETON(1, shape_base);
#undef BASE_SINGLETON
}

static void value_ui_categories(struct data_dump *out,
	const struct category_reference *category, int count)
{
	int i;

	if (!category) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(out, ",");
		dump_printf(out, "{\"name\":");
		json_string(out, category[i].name);
		dump_printf(out, ",\"priority\":");
		json_int(out, category[i].priority);
		dump_printf(out, ",\"priority_set\":");
		json_bool(out, category[i].priority_set);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void value_ui_object_properties(struct data_dump *out,
	const struct bound_object_property *property, int count)
{
	int i;

	if (!property) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		if (i) dump_printf(out, ",");
		dump_printf(out, "{\"type\":");
		json_int(out, property[i].type);
		dump_printf(out, ",\"index\":");
		json_int(out, property[i].index);
		dump_printf(out, ",\"value\":");
		json_int(out, property[i].value);
		dump_printf(out, ",\"have_value\":");
		json_bool(out, property[i].have_value);
		dump_printf(out, ",\"isaux\":");
		json_bool(out, property[i].isaux);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void value_ui_player_abilities(struct data_dump *out,
	const struct bound_player_ability *ability, int count)
{
	int i;

	if (!ability) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		struct fields f;
		if (i) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_named_ref(&f, "ability", ability[i].ability, "player_properties",
			player_ability_index(ability[i].ability),
			ability[i].ability ? ability[i].ability->name : NULL);
		field_int(&f, "value", ability[i].value);
		field_bool(&f, "have_value", ability[i].have_value);
		field_bool(&f, "isaux", ability[i].isaux);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void value_ui_shortened_buffer(struct data_dump *out,
	const struct ui_entry *entry)
{
	int i;
	int offset = 0;

	dump_printf(out, "[");
	for (i = 0; i < DUMP_MAX_SHORTENED; ++i) {
		int j;
		int capacity = i + 2;
		for (j = 0; j < capacity; ++j) {
			if (i || j) dump_printf(out, ",");
			/* Upstream initializes each segment through its terminating null,
			 * but need not initialize spare bytes after a shorter label. */
			if (j <= entry->nshortened[i])
				json_uint(out, (uint32_t)entry->shortened_buffer[offset + j]);
			else
				dump_printf(out, "null");
		}
		offset += capacity;
	}
	dump_printf(out, "]");
}

static void dump_ui_entries(struct data_dump *out)
{
	int count = oracle_ui_entry_count();
	int index;
	struct fields state;

	table_summary(out, "ui_entry_state", 1);
	entry_start(out, &state, "ui_entry_state", 0);
	field_int(&state, "n_entry", count);
	field_int(&state, "nalloc_entry", oracle_ui_entry_allocated());
	field_int(&state, "n_category", oracle_ui_category_count());
	field_int(&state, "nalloc_category", oracle_ui_category_allocated());
	entry_end(out);

	table_summary(out, "ui_entries", (size_t)count);
	for (index = 0; index < count; ++index) {
		const struct ui_entry *entry = oracle_ui_entry_at(index);
		struct fields f;
		int i;
		if (!entry) {
			out->ok = false;
			return;
		}
		entry_start(out, &f, "ui_entries", index);
		field_string(&f, "name", entry->name);
		field_start(&f, "categories");
		value_ui_categories(out, entry->categories, entry->n_category);
		field_start(&f, "obj_props");
		value_ui_object_properties(out, entry->obj_props, entry->n_obj_prop);
		field_start(&f, "p_abilities");
		value_ui_player_abilities(out, entry->p_abilities, entry->n_p_ability);
		field_start(&f, "label");
		json_wchars(out, entry->label, entry->nlabel);
		field_start(&f, "shortened_labels");
		dump_printf(out, "[");
		for (i = 0; i < DUMP_MAX_SHORTENED; ++i) {
			if (i) dump_printf(out, ",");
			json_wchars(out, entry->shortened_labels[i], entry->nshortened[i]);
		}
		dump_printf(out, "]");
		field_start(&f, "shortened_buffer");
		value_ui_shortened_buffer(out, entry);
		field_int_array(&f, "nshortened", entry->nshortened,
			DUMP_MAX_SHORTENED);
		field_int(&f, "nlabel", entry->nlabel);
		field_int(&f, "renderer_index", entry->renderer_index);
		field_int(&f, "combiner_index", entry->combiner_index);
		field_int(&f, "default_priority", entry->default_priority);
		field_int(&f, "param_index", entry->param_index);
		field_int(&f, "flags", entry->flags);
		field_int(&f, "n_category", entry->n_category);
		field_int(&f, "nalloc_category", entry->nalloc_category);
		field_int(&f, "n_obj_prop", entry->n_obj_prop);
		field_int(&f, "nalloc_obj_prop", entry->nalloc_obj_prop);
		field_int(&f, "n_p_ability", entry->n_p_ability);
		field_int(&f, "nalloc_p_ability", entry->nalloc_p_ability);
		entry_end(out);
	}
}

static void dump_ui_renderers(struct data_dump *out)
{
	int count = oracle_ui_renderer_count();
	int i;
	struct fields state;

	table_summary(out, "ui_entry_renderer_state", 1);
	entry_start(out, &state, "ui_entry_renderer_state", 0);
	field_int(&state, "renderer_count", count);
	field_int(&state, "renderer_allocated", oracle_ui_renderer_allocated());
	entry_end(out);

	table_summary(out, "ui_entry_renderers", (size_t)count);
	for (i = 0; i < count; ++i) {
		const struct renderer_info *renderer = oracle_ui_renderer_at(i);
		struct fields f;
		if (!renderer) {
			out->ok = false;
			return;
		}
		entry_start(out, &f, "ui_entry_renderers", i);
		field_string(&f, "name", renderer->name);
		field_string(&f, "comb_rend_nm", renderer->comb_rend_nm);
		field_int_array(&f, "colors", renderer->colors, renderer->ncolors);
		field_int_array(&f, "label_colors", renderer->label_colors,
			renderer->nlabcolors);
		field_start(&f, "symbols");
		json_wchars(out, renderer->symbols, renderer->nsym);
		field_start(&f, "units_label");
		json_wchars(out, renderer->units_label, renderer->units_nlabel);
		{
			const char *backend = oracle_ui_renderer_backend_name(renderer);
			if (renderer->backend && !backend) out->ok = false;
			field_string(&f, "backend", backend);
		}
		field_int(&f, "combined_renderer_index", renderer->combined_renderer_index);
		field_int(&f, "combiner_index", renderer->combiner_index);
		field_int(&f, "ncolors", renderer->ncolors);
		field_int(&f, "nlabcolors", renderer->nlabcolors);
		field_int(&f, "nsym", renderer->nsym);
		field_int(&f, "ndigit", renderer->ndigit);
		field_int(&f, "sign", renderer->sign);
		field_int(&f, "units_nlabel", renderer->units_nlabel);
		entry_end(out);
	}
}

static void field_nullable_uint(struct fields *fields, const char *name,
	const void *pointer, uintmax_t value)
{
	field_start(fields, name);
	if (pointer) json_uint(fields->out, value); else dump_printf(fields->out, "null");
}

static void dump_visual_maps(struct data_dump *out)
{
	int i, j;
	int flavor_limit = flavor_max_index() + 1;

	table_summary(out, "visual_monsters", z_info->r_max);
	for (i = 0; i < z_info->r_max; ++i) {
		struct fields f;
		entry_start(out, &f, "visual_monsters", i);
		field_nullable_uint(&f, "attr", monster_x_attr,
			monster_x_attr ? monster_x_attr[i] : 0);
		field_nullable_uint(&f, "char", monster_x_char,
			monster_x_char ? (uint32_t)monster_x_char[i] : 0);
		entry_end(out);
	}
	table_summary(out, "visual_objects", z_info->k_max);
	for (i = 0; i < z_info->k_max; ++i) {
		struct fields f;
		entry_start(out, &f, "visual_objects", i);
		field_nullable_uint(&f, "attr", kind_x_attr, kind_x_attr ? kind_x_attr[i] : 0);
		field_nullable_uint(&f, "char", kind_x_char,
			kind_x_char ? (uint32_t)kind_x_char[i] : 0);
		entry_end(out);
	}
	table_summary(out, "visual_features", FEAT_MAX * LIGHTING_MAX);
	for (j = 0; j < LIGHTING_MAX; ++j) for (i = 0; i < FEAT_MAX; ++i) {
		struct fields f;
		entry_start(out, &f, "visual_features", j * FEAT_MAX + i);
		field_int(&f, "lighting", j);
		field_int(&f, "feature", i);
		field_nullable_uint(&f, "attr", feat_x_attr[j],
			feat_x_attr[j] ? feat_x_attr[j][i] : 0);
		field_nullable_uint(&f, "char", feat_x_char[j],
			feat_x_char[j] ? (uint32_t)feat_x_char[j][i] : 0);
		entry_end(out);
	}
	table_summary(out, "visual_traps", z_info->trap_max * LIGHTING_MAX);
	for (j = 0; j < LIGHTING_MAX; ++j) for (i = 0; i < z_info->trap_max; ++i) {
		struct fields f;
		entry_start(out, &f, "visual_traps", j * z_info->trap_max + i);
		field_int(&f, "lighting", j);
		field_int(&f, "trap", i);
		field_nullable_uint(&f, "attr", trap_x_attr[j],
			trap_x_attr[j] ? trap_x_attr[j][i] : 0);
		field_nullable_uint(&f, "char", trap_x_char[j],
			trap_x_char[j] ? (uint32_t)trap_x_char[j][i] : 0);
		entry_end(out);
	}
	table_summary(out, "visual_flavors", (size_t)flavor_limit);
	for (i = 0; i < flavor_limit; ++i) {
		struct fields f;
		entry_start(out, &f, "visual_flavors", i);
		field_nullable_uint(&f, "attr", flavor_x_attr,
			flavor_x_attr ? flavor_x_attr[i] : 0);
		field_nullable_uint(&f, "char", flavor_x_char,
			flavor_x_char ? (uint32_t)flavor_x_char[i] : 0);
		entry_end(out);
	}
	table_summary(out, "visual_projections", PROJ_MAX * BOLT_MAX);
	for (j = 0; j < PROJ_MAX; ++j) for (i = 0; i < BOLT_MAX; ++i) {
		struct fields f;
		entry_start(out, &f, "visual_projections", j * BOLT_MAX + i);
		field_int(&f, "projection", j);
		field_int(&f, "motion", i);
		field_uint(&f, "attr", proj_to_attr[j][i]);
		field_uint(&f, "char", (uint32_t)proj_to_char[j][i]);
		entry_end(out);
	}
}

static void dump_ui_knowledge(struct data_dump *out)
{
	int count = oracle_ui_monster_category_count();
	int i;
	struct fields state;

	table_summary(out, "ui_knowledge_state", 1);
	entry_start(out, &state, "ui_knowledge_state", 0);
	field_bool(&state, "initialized", count > 0);
	field_int(&state, "n_monster_group", count);
	entry_end(out);
	if (!count) return; /* textui_init() has not run at the first boundary. */

	table_summary(out, "ui_monster_categories", (size_t)count);
	for (i = 0; i < count; ++i) {
		const struct ui_monster_category *category =
			oracle_ui_monster_category_at(i);
		struct fields f;
		if (!category) {
			out->ok = false;
			return;
		}
		entry_start(out, &f, "ui_monster_categories", i);
		field_ref(&f, "next", category->next, "ui_monster_categories", i + 1);
		field_string(&f, "name", category->name);
		field_start(&f, "inc_bases");
		if (!category->inc_bases) {
			dump_printf(out, "null");
		} else {
			int j;
			dump_printf(out, "[");
			for (j = 0; j < category->n_inc_bases; ++j) {
				const struct monster_base *base = category->inc_bases[j];
				if (j) dump_printf(out, ",");
				if (!base) {
					dump_printf(out, "null");
				} else {
					dump_printf(out, "{\"table\":\"monster_bases\",\"index\":");
					json_int(out, monster_base_index(base));
					dump_printf(out, ",\"name\":");
					json_string(out, base->name);
					dump_printf(out, "}");
				}
			}
			dump_printf(out, "]");
		}
		field_bits(&f, "inc_flags", category->inc_flags, RF_SIZE);
		field_int(&f, "n_inc_bases", category->n_inc_bases);
		field_int(&f, "max_inc_bases", category->max_inc_bases);
		field_bool(&f, "include_fully_known", category->include_fully_known);
		field_bool(&f, "include_not_fully_known",
			category->include_not_fully_known);
		entry_end(out);
	}
}

static void value_visual_color_cycle(struct data_dump *out,
	const struct visuals_color_cycle *cycle)
{
	struct fields f;

	f.out = out;
	f.count = 0;
	dump_printf(out, "{");
	field_uint8_array(&f, "steps", cycle->steps, cycle->max_steps);
	field_uint(&f, "max_steps", cycle->max_steps);
	field_string(&f, "cycle_name", cycle->cycle_name);
	field_uint(&f, "invalid_color", cycle->invalid_color);
	dump_printf(out, "}");
}

static void value_visual_cycle_groups(struct data_dump *out,
	const struct visuals_cycler *cycler)
{
	size_t i;

	if (!cycler->groups) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < cycler->max_groups; ++i) {
		const struct visuals_cycle_group *group = cycler->groups[i];
		struct fields f;
		size_t j;
		if (!group) {
			out->ok = false;
			return;
		}
		if (i) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_start(&f, "cycles");
		if (!group->cycles) {
			dump_printf(out, "null");
		} else {
			dump_printf(out, "[");
			for (j = 0; j < group->max_cycles; ++j) {
				if (!group->cycles[j]) {
					out->ok = false;
					return;
				}
				if (j) dump_printf(out, ",");
				value_visual_color_cycle(out, group->cycles[j]);
			}
			dump_printf(out, "]");
		}
		field_uint(&f, "max_cycles", group->max_cycles);
		field_string(&f, "group_name", group->group_name);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void dump_visual_cycles(struct data_dump *out)
{
	const struct visuals_cycler *cycler = oracle_visuals_cycler();
	const struct visuals_flicker *flicker = oracle_visuals_flicker();
	struct fields f;
	size_t count = oracle_visuals_race_cycle_count();
	size_t i;

	if (!cycler || !flicker) {
		out->ok = false;
		return;
	}
	table_summary(out, "visuals_cyclers", 1);
	entry_start(out, &f, "visuals_cyclers", 0);
	field_start(&f, "groups");
	value_visual_cycle_groups(out, cycler);
	field_uint(&f, "max_groups", cycler->max_groups);
	entry_end(out);

	table_summary(out, "visuals_flickers", 1);
	entry_start(out, &f, "visuals_flickers", 0);
	field_uint8_array(&f, "cycles", flicker->cycles,
		flicker->max_cycles * flicker->colors_per_cycle);
	field_uint(&f, "max_cycles", flicker->max_cycles);
	field_uint(&f, "colors_per_cycle", flicker->colors_per_cycle);
	entry_end(out);

	/* The anonymous race map has three fields in this order.  Unused slots are
	 * indeterminate upstream, so the guarded read seam reports their state
	 * without loading them. */
	table_summary(out, "visuals_race_cycles", 1);
	entry_start(out, &f, "visuals_race_cycles", 0);
	field_start(&f, "race");
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		const struct visuals_color_cycle *cycle = NULL;
		bool initialized = oracle_visuals_race_cycle_at(i, &cycle);
		if (i) dump_printf(out, ",");
		if (!initialized) {
			dump_printf(out, "{\"status\":\"uninitialised\"}");
		} else if (!cycle) {
			dump_printf(out, "null");
		} else {
			const char *group = oracle_visuals_cycle_group_name(cycle);
			if (!group) {
				out->ok = false;
				return;
			}
			dump_printf(out, "{\"table\":\"visuals_color_cycles\",\"group\":");
			json_string(out, group);
			dump_printf(out, ",\"name\":");
			json_string(out, cycle->cycle_name);
			dump_printf(out, "}");
		}
	}
	dump_printf(out, "]");
	field_uint(&f, "max_entries", count);
	field_uint(&f, "alloc_size", oracle_visuals_race_cycle_allocated());
	entry_end(out);
}

static void dump_alloc_entries(struct data_dump *out, const char *table,
	const alloc_entry *entries, int count)
{
	int i;

	if (count < 0 || (count && !entries)) {
		out->ok = false;
		return;
	}
	table_summary(out, table, (size_t)count);
	for (i = 0; i < count; ++i) {
		struct fields f;
		entry_start(out, &f, table, i);
		field_int(&f, "index", entries[i].index);
		field_int(&f, "level", entries[i].level);
		field_int(&f, "prob1", entries[i].prob1);
		field_int(&f, "prob2", entries[i].prob2);
		field_int(&f, "prob3", entries[i].prob3);
		entry_end(out);
	}
}

static void dump_uint32_table(struct data_dump *out, const char *table,
	const uint32_t *values, size_t count)
{
	size_t i;

	if (count && !values) {
		out->ok = false;
		return;
	}
	table_summary(out, table, count);
	for (i = 0; i < count; ++i) {
		struct fields f;
		entry_start(out, &f, table, (intmax_t)i);
		field_uint(&f, "value", values[i]);
		entry_end(out);
	}
}

static void dump_derived_allocations(struct data_dump *out)
{
	const alloc_entry *entries;
	const struct money *money;
	const uint32_t *values;
	size_t size;
	int count;
	int i;

	entries = oracle_alloc_race_table(&count);
	dump_alloc_entries(out, "alloc_race_table", entries, count);
	entries = oracle_alloc_ego_table(&count);
	dump_alloc_entries(out, "alloc_ego_table", entries, count);

	money = oracle_money_table(&count);
	if (count < 0 || (count && !money)) {
		out->ok = false;
		return;
	}
	table_summary(out, "money_type", (size_t)count);
	for (i = 0; i < count; ++i) {
		struct fields f;
		entry_start(out, &f, "money_type", i);
		field_string(&f, "name", money[i].name);
		field_int(&f, "type", money[i].type);
		entry_end(out);
	}

	values = oracle_obj_alloc_table(&size);
	dump_uint32_table(out, "obj_alloc", values, size);
	values = oracle_obj_alloc_great_table(&size);
	dump_uint32_table(out, "obj_alloc_great", values, size);
	values = oracle_obj_total_tval_table(&size);
	dump_uint32_table(out, "obj_total_tval", values, size);
	values = oracle_obj_total_tval_great_table(&size);
	dump_uint32_table(out, "obj_total_tval_great", values, size);
}

static void dump_ignore_data(struct data_dump *out)
{
	int i, j;

	table_summary(out, "ego_ignore", z_info->e_max * ITYPE_MAX);
	for (i = 0; i < z_info->e_max; ++i) for (j = 0; j < ITYPE_MAX; ++j) {
		struct fields f;
		entry_start(out, &f, "ego_ignore", i * ITYPE_MAX + j);
		field_int(&f, "ego", i);
		field_int(&f, "type", j);
		field_start(&f, "ignored");
		if (ego_ignore_types && ego_ignore_types[i])
			json_bool(out, ego_ignore_types[i][j]);
		else
			dump_printf(out, "null");
		entry_end(out);
	}
	table_summary(out, "ignore_level", ignore_size);
	for (i = 0; i < (int)ignore_size; ++i) {
		struct fields f;
		entry_start(out, &f, "ignore_level", i);
		field_uint(&f, "value", ignore_level[i]);
		entry_end(out);
	}
}

static void value_tunnel_profile(struct data_dump *out,
	const struct tunnel_profile *profile)
{
	struct fields f;

	f.out = out;
	f.count = 0;
	dump_printf(out, "{");
	field_string(&f, "name", profile->name);
	field_int(&f, "rnd", profile->rnd);
	field_int(&f, "chg", profile->chg);
	field_int(&f, "con", profile->con);
	field_int(&f, "pen", profile->pen);
	field_int(&f, "jct", profile->jct);
	dump_printf(out, "}");
}

static void value_streamer_profile(struct data_dump *out,
	const struct streamer_profile *profile)
{
	struct fields f;

	f.out = out;
	f.count = 0;
	dump_printf(out, "{");
	field_string(&f, "name", profile->name);
	field_int(&f, "den", profile->den);
	field_int(&f, "rng", profile->rng);
	field_int(&f, "mag", profile->mag);
	field_int(&f, "mc", profile->mc);
	field_int(&f, "qua", profile->qua);
	field_int(&f, "qc", profile->qc);
	dump_printf(out, "}");
}

static void value_room_profiles(struct data_dump *out,
	const struct room_profile *profile, int count)
{
	int i;

	if (!profile) {
		dump_printf(out, "null");
		return;
	}
	dump_printf(out, "[");
	for (i = 0; i < count; ++i) {
		struct fields f;
		if (i) dump_printf(out, ",");
		f.out = out;
		f.count = 0;
		dump_printf(out, "{");
		field_ref(&f, "next", profile[i].next, "room_profiles", i + 1);
		field_string(&f, "name", profile[i].name);
		{
			const char *builder = oracle_room_builder_name(&profile[i]);
			if (profile[i].builder && !builder) out->ok = false;
			field_string(&f, "builder", builder);
		}
		field_int(&f, "rating", profile[i].rating);
		field_int(&f, "height", profile[i].height);
		field_int(&f, "width", profile[i].width);
		field_int(&f, "level", profile[i].level);
		field_bool(&f, "pit", profile[i].pit);
		field_int(&f, "rarity", profile[i].rarity);
		field_int(&f, "cutoff", profile[i].cutoff);
		dump_printf(out, "}");
	}
	dump_printf(out, "]");
}

static void dump_cave_profiles(struct data_dump *out)
{
	int i;

	table_summary(out, "cave_profiles", z_info->profile_max);
	for (i = 0; i < z_info->profile_max; ++i) {
		const struct cave_profile *profile = oracle_cave_profile_at(i);
		struct fields f;
		if (!profile) {
			out->ok = false;
			return;
		}
		entry_start(out, &f, "cave_profiles", i);
		field_ref(&f, "next", profile->next, "cave_profiles", i + 1);
		field_string(&f, "name", profile->name);
		{
			const char *builder = oracle_cave_builder_name(profile);
			if (profile->builder && !builder) out->ok = false;
			field_string(&f, "builder", builder);
		}
		field_int(&f, "block_size", profile->block_size);
		field_int(&f, "dun_rooms", profile->dun_rooms);
		field_int(&f, "dun_unusual", profile->dun_unusual);
		field_int(&f, "max_rarity", profile->max_rarity);
		field_int(&f, "n_room_profiles", profile->n_room_profiles);
		field_start(&f, "tun");
		value_tunnel_profile(out, &profile->tun);
		field_start(&f, "str");
		value_streamer_profile(out, &profile->str);
		field_start(&f, "room_profiles");
		value_room_profiles(out, profile->room_profiles, profile->n_room_profiles);
		field_int(&f, "min_level", profile->min_level);
		field_int(&f, "alloc", profile->alloc);
		entry_end(out);
	}
}

/* The replay keymap (T2.15, M1 review finding F2).
 *
 * ui-input.c:inkey_ex applies keymap_find() to every key it returns, replayed
 * keys included, so a recorded key means what the keymap table says: pref.prf
 * maps "3" to ";3", and ";" is Walk. textui_init() loads that table (main.c runs
 * it after init_angband()), so it is empty at the after-store-init and after-init
 * boundaries and complete at after-textui-init. upstream keeps the list private and offers only
 * keymap_find(), so the table is enumerated by asking it for every trigger in a
 * stated domain. Entries are ordered by mode, code, mods, not by the C list,
 * which keymap_add() keeps free of duplicate triggers: lookup is by exact
 * (code, mods) and does not depend on list order. "user" is not observable. */
#define KEYMAP_PROBE_CODES 0x10000 /* every ASCII, special key (0x80-0x9f) and ESCAPE (0xe000) code */
#define KEYMAP_PROBE_MODS 0x20 /* every combination of the five KC_MOD_ bits */

struct keymap_found {
	int mode;
	keycode_t code;
	uint8_t mods;
	const struct keypress *actions;
};

static void dump_keypress_text(struct data_dump *out, const struct keypress *keys,
	bool expand_backslash)
{
	char text[1024];

	keypress_to_text(text, sizeof(text), keys, expand_backslash);
	json_string(out, text);
}

static void dump_keymaps(struct data_dump *out)
{
	struct keymap_found *found = NULL;
	size_t count = 0;
	size_t allocated = 0;
	size_t per_mode[KEYMAP_MODE_MAX] = { 0 };
	size_t i;
	int mode;
	struct fields state;

	for (mode = 0; mode < KEYMAP_MODE_MAX; ++mode) {
		keycode_t code;
		for (code = 0; code < KEYMAP_PROBE_CODES; ++code) {
			unsigned int mods;
			for (mods = 0; mods < KEYMAP_PROBE_MODS; ++mods) {
				struct keypress trigger = { EVT_KBRD, code, (uint8_t)mods };
				const struct keypress *actions = keymap_find(mode, trigger);

				if (!actions) continue;
				if (count == allocated) {
					size_t grown = allocated ? allocated * 2 : 512;
					struct keymap_found *larger =
						realloc(found, grown * sizeof(*found));
					if (!larger) {
						free(found);
						out->ok = false;
						return;
					}
					found = larger;
					allocated = grown;
				}
				found[count].mode = mode;
				found[count].code = code;
				found[count].mods = (uint8_t)mods;
				found[count].actions = actions;
				++count;
				++per_mode[mode];
			}
		}
	}

	table_summary(out, "keymap_state", 1);
	entry_start(out, &state, "keymap_state", 0);
	field_bool(&state, "initialized", count > 0);
	field_int(&state, "modes", KEYMAP_MODE_MAX);
	field_uint(&state, "n_orig", per_mode[KEYMAP_MODE_ORIG]);
	field_uint(&state, "n_rogue", per_mode[KEYMAP_MODE_ROGUE]);
	field_uint(&state, "probe_codes", KEYMAP_PROBE_CODES);
	field_uint(&state, "probe_mods", KEYMAP_PROBE_MODS);
	entry_end(out);
	if (!count) { /* textui_init() has not run at the first boundary. */
		free(found);
		return;
	}

	table_summary(out, "keymaps", count);
	for (i = 0; i < count; ++i) {
		struct fields f;
		struct keypress trigger[2] = {
			{ EVT_KBRD, found[i].code, found[i].mods }, { EVT_NONE, 0, 0 }
		};
		size_t n = 0;
		size_t j;

		while (found[i].actions[n].type) ++n;
		entry_start(out, &f, "keymaps", (intmax_t)i);
		field_int(&f, "mode", found[i].mode);
		field_string(&f, "mode_name",
			found[i].mode == KEYMAP_MODE_ORIG ? "original" : "roguelike");
		field_uint(&f, "trigger_code", found[i].code);
		field_uint(&f, "trigger_mods", found[i].mods);
		field_start(&f, "trigger_text");
		dump_keypress_text(out, trigger, true);
		field_uint(&f, "n_actions", n);
		field_start(&f, "actions");
		dump_printf(out, "[");
		for (j = 0; j < n; ++j) {
			if (j) dump_printf(out, ",");
			dump_printf(out, "{\"type\":");
			json_uint(out, found[i].actions[j].type);
			dump_printf(out, ",\"code\":");
			json_uint(out, found[i].actions[j].code);
			dump_printf(out, ",\"mods\":");
			json_uint(out, found[i].actions[j].mods);
			dump_printf(out, "}");
		}
		dump_printf(out, "]");
		field_start(&f, "action_text");
		dump_keypress_text(out, found[i].actions, false);
		entry_end(out);
	}
	free(found);
}

static void dump_all_tables(struct data_dump *out)
{
	dump_z_info(out);
	dump_world(out);
	dump_projections(out);
	dump_ui_renderers(out);
	dump_ui_entries(out);
	dump_player_abilities(out);
	dump_feature_records(out);
	dump_object_bases(out);
	dump_slays(out);
	dump_brands(out);
	dump_pain_messages(out);
	dump_monster_bases(out);
	dump_summons(out);
	dump_curses(out);
	dump_player_shapes(out);
	dump_object_kinds(out);
	dump_activations(out);
	dump_egos(out);
	dump_histories(out);
	dump_player_bodies(out);
	dump_player_races(out);
	dump_realms(out);
	dump_player_classes(out);
	dump_artifacts(out);
	dump_object_properties(out);
	dump_timed_effects(out);
	dump_blow_methods(out);
	dump_blow_effects(out);
	dump_monster_spells(out);
	dump_monster_races(out);
	dump_pits(out);
	dump_monster_lore(out);
	dump_traps(out);
	dump_chest_traps(out);
	dump_quests(out);
	dump_flavor_records(out);
	dump_hints(out);
	dump_names(out);
	dump_stores(out);
	dump_cave_profiles(out);
	dump_vaults(out);
	dump_room_templates(out);
	dump_runes(out);
	dump_special_kind_refs(out);
	dump_visual_maps(out);
	dump_visual_cycles(out);
	dump_ui_knowledge(out);
	dump_keymaps(out);
	dump_derived_allocations(out);
	dump_ignore_data(out);
}

static bool write_header(struct data_dump *out, const char *boundary,
	const char *output_directory)
{
	char identity_path[1024];
	char line[4096];
	FILE *identity;
	int count = 0;
	int path_length;
	bool ok = true;

	path_length = snprintf(identity_path, sizeof(identity_path), "%s/BUILD_ID",
		output_directory);
	if (path_length < 0 || path_length >= (int)sizeof(identity_path)) return false;
	identity = fopen(identity_path, "rb");
	if (!identity) return false;

	dump_printf(out, "{\"record\":\"header\",\"format\":\"angband-rs/data-dump@1\",\"boundary\":");
	json_string(out, boundary);
	dump_printf(out, ",\"build\":{");
	while (fgets(line, sizeof(line), identity)) {
		char *equal;
		char *end;
		size_t length = strlen(line);

		if (!strchr(line, '\n') && !feof(identity)) {
			ok = false;
			break;
		}
		end = line + length;
		while (end > line && (end[-1] == '\n' || end[-1] == '\r')) *--end = '\0';
		equal = strchr(line, '=');
		if (!equal || equal == line) {
			ok = false;
			break;
		}
		*equal++ = '\0';
		dump_printf(out, count ? "," : "");
		json_string(out, line);
		dump_printf(out, ":");
		json_string(out, equal);
		++count;
	}
	if (ferror(identity)) ok = false;
	if (fclose(identity)) ok = false;
	if (!count) ok = false;
	dump_printf(out, "}}\n");
	return ok && out->ok;
}

bool oracle_dump_data(const char *boundary, const char *output_directory)
{
	struct data_dump out;
	int length;
	bool result;

	if (!boundary || !output_directory || !*output_directory ||
		(strcmp(boundary, "after-store-init") &&
		 strcmp(boundary, "after-init") &&
		 strcmp(boundary, "after-textui-init")) || !z_info)
		return false;
	length = snprintf(out.path, sizeof(out.path), "%s/data-%s.jsonl",
		output_directory, boundary);
	if (length < 0 || length >= (int)sizeof(out.path)) return false;
	out.file = fopen(out.path, "wbx");
	if (!out.file) return false;
	out.ok = true;

	if (write_header(&out, boundary, output_directory)) dump_all_tables(&out);
	else out.ok = false;
	if (ferror(out.file)) out.ok = false;
	result = out.ok;
	if (fclose(out.file)) result = false;
	if (!result) (void)remove(out.path);
	return result;
}
