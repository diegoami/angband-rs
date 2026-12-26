/* Exercise property learning with synthetic kinds, aliases and objects. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "obj-curse.h"
#include "obj-knowledge.h"
#include "obj-properties.h"
#include "obj-slays.h"
#include "obj-tval.h"
#include "player.h"
#include "project.h"
#include "store.h"
#include "z-quark.h"

extern struct init_module rune_module;

enum { SEED = 321, BRAND_COUNT = 4, SLAY_COUNT = 4, CURSE_COUNT = 2 };

struct fixture {
	struct player actor;
	struct object learned, gear, gear_known, stock, stock_known;
	struct store shop;
	bool known_brands[BRAND_COUNT], known_slays[SLAY_COUNT];
	bool gear_brands[BRAND_COUNT], gear_slays[SLAY_COUNT];
	bool stock_brands[BRAND_COUNT], stock_slays[SLAY_COUNT];
	struct curse_data known_curses[CURSE_COUNT], gear_curses[CURSE_COUNT];
};

struct event_record {
	game_event_type event;
	int type;
};

static struct event_record observed[16];
static size_t observed_count;
static struct object_kind kind = { .kidx = 1, .tval = TV_FLASK, .aware = true };
static struct angband_constants constants = {
	.brand_max = BRAND_COUNT, .slay_max = SLAY_COUNT, .curse_max = CURSE_COUNT,
	.ordinary_kind_max = 2, .store_max = 1, .property_max = OF_MAX - 1 + OBJ_MOD_MAX
};
static struct brand brand_table[BRAND_COUNT] = {
	{ 0 }, { .name = "stripe" }, { .name = "stripe" }, { .name = "spot" }
};
static struct slay slay_table[SLAY_COUNT] = {
	{ 0 },
	{ .name = "first", .base = "group-a", .race_flag = 1 },
	{ .name = "second", .base = "group-a", .race_flag = 1 },
	{ .name = "third", .base = "group-b", .race_flag = 1 }
};
static struct curse curse_table[CURSE_COUNT] = { { 0 }, { .name = "mark" } };
static struct obj_property properties[OF_MAX - 1 + OBJ_MOD_MAX];
static struct projection elements[ELEM_HIGH_MAX];

static const game_event_type events[] = {
	EVENT_SOUND, EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT
};

static void record_event(game_event_type event, game_event_data *data, void *unused)
{
	(void)unused;
	if (observed_count == sizeof(observed) / sizeof(*observed)) abort();
	observed[observed_count++] = (struct event_record){
		.event = event, .type = data ? data->message.type : -1
	};
}

static struct object plain_item(void)
{
	return (struct object){ .kind = &kind, .tval = TV_FLASK, .number = 1 };
}

static void setup(struct fixture *f)
{
	memset(f, 0, sizeof(*f));
	f->learned.brands = f->known_brands;
	f->learned.slays = f->known_slays;
	f->learned.curses = f->known_curses;
	f->gear = plain_item();
	f->gear.to_a = -4;
	f->gear.to_h = 2;
	f->gear.to_d = 6;
	f->gear.modifiers[0] = -3;
	f->gear.el_info[ELEM_FIRE].res_level = -1;
	f->gear.brands = f->gear_brands;
	f->gear.slays = f->gear_slays;
	f->gear.curses = f->gear_curses;
	of_on(f->gear.flags, OF_FREE_ACT);
	f->gear_brands[2] = true;
	f->gear_slays[2] = true;
	f->gear_curses[1] = (struct curse_data){ .power = 7, .timeout = 19 };
	f->gear_known = plain_item();
	f->gear_known.notice = OBJ_NOTICE_ASSESSED;
	f->gear.known = &f->gear_known;

	f->stock = plain_item();
	f->stock.brands = f->stock_brands;
	f->stock.slays = f->stock_slays;
	f->stock_brands[1] = true;
	f->stock_slays[1] = true;
	f->stock_known = plain_item();
	f->stock_known.notice = OBJ_NOTICE_ASSESSED;
	f->stock.known = &f->stock_known;
	f->shop = (struct store){
		.feat = FEAT_STORE_GENERAL, .stock = &f->stock, .stock_k = &f->stock_known
	};
	f->actor = (struct player){
		.obj_k = &f->learned, .gear = &f->gear, .gear_k = &f->gear_known
	};
	player = &f->actor;
	OPT(player, use_sound) = true;
	stores = &f->shop;
	Rand_quick = true;
	Rand_value = SEED;
	messages_init();
}

static void free_observed_properties(struct object *known)
{
	mem_free(known->brands);
	mem_free(known->slays);
	mem_free(known->curses);
}

static void cleanup(struct fixture *f)
{
	free_observed_properties(&f->gear_known);
	free_observed_properties(&f->stock_known);
	messages_free();
	player = NULL;
	stores = NULL;
}

static int property_mask(const bool *selected, size_t count)
{
	int mask = 0;
	if (selected) {
		for (size_t i = 0; i < count; ++i) {
			if (selected[i]) mask |= 1 << i;
		}
	}
	return mask;
}

static void report(const struct fixture *f, const char *label, const struct object *known)
{
	const struct object *records[] = { &f->learned, known, &f->gear_known, &f->stock_known };
	printf("property-learn %s %" PRIu32 " %d %d %d ", label, Rand_value,
		messages_num(), message_type(0), !!(known->notice & OBJ_NOTICE_ASSESSED));
	for (size_t i = 0; i < sizeof(records) / sizeof(*records); ++i) {
		const struct object *record = records[i];
		printf("%d:%d:%d:%d:%d:%d:%d:%d:%d: ", record->to_a, record->to_h,
			record->to_d, record->modifiers[0], record->el_info[ELEM_FIRE].res_level,
			property_mask(record->brands, BRAND_COUNT), property_mask(record->slays, SLAY_COUNT),
			record->curses ? record->curses[1].power : 0, of_has(record->flags, OF_FREE_ACT));
	}
	printf("%zu", observed_count);
	for (size_t i = 0; i < observed_count; ++i) {
		printf(" %d:%d", observed[i].event, observed[i].type);
	}
	puts("");
}

static void learn(struct fixture *f, const char *label, struct object *target)
{
	observed_count = 0;
	object_learn_unknown_rune(&f->actor, target);
	report(f, label, target->known);
}

static void mixed(void)
{
	struct fixture f;
	setup(&f);
	for (int step = 1; step <= 10; ++step) {
		char label[20];
		snprintf(label, sizeof(label), "mixed-%d", step);
		learn(&f, label, &f.gear);
	}
	cleanup(&f);
}

static void detached(void)
{
	struct fixture f;
	struct object actual = plain_item();
	struct object known = plain_item();
	bool selection[BRAND_COUNT] = { false, false, true, false };
	setup(&f);
	actual.brands = selection;
	actual.known = &known;
	learn(&f, "detached-first", &actual);
	learn(&f, "detached-assess", &actual);
	learn(&f, "detached-idempotent", &actual);
	free_observed_properties(&known);
	cleanup(&f);
}

static void already_remembered(void)
{
	struct fixture f;
	struct object actual = plain_item();
	struct object known = plain_item();
	setup(&f);
	actual.to_a = -4;
	known.to_a = -4;
	actual.known = &known;
	learn(&f, "already-remembered", &actual);
	free_observed_properties(&known);
	cleanup(&f);
}

static void learn_from_stock(void)
{
	struct fixture f;
	setup(&f);
	learn(&f, "stock", &f.stock);
	cleanup(&f);
}

int main(void)
{
	z_info = &constants;
	brands = brand_table;
	slays = slay_table;
	curses = curse_table;
	obj_properties = properties;
	projections = elements;
	for (int i = 1; i < OF_MAX; ++i) {
		properties[i - 1] = (struct obj_property){
			.type = OBJ_PROPERTY_FLAG, .index = i, .subtype = OFT_NONE
		};
	}
	properties[OF_FREE_ACT - 1].subtype = OFT_PROT;
	properties[OF_FREE_ACT - 1].name = "flag";
	for (int i = 0; i < OBJ_MOD_MAX; ++i) {
		properties[OF_MAX - 1 + i] = (struct obj_property){
			.type = OBJ_PROPERTY_MOD, .index = i, .name = "modifier"
		};
	}
	for (int i = 0; i < ELEM_HIGH_MAX; ++i) {
		elements[i].name = "element";
	}
	for (size_t i = 0; i < sizeof(events) / sizeof(*events); ++i) {
		event_add_handler(events[i], record_event, NULL);
	}
	quarks_init();
	rune_module.init();
	mixed();
	detached();
	already_remembered();
	learn_from_stock();
	rune_module.cleanup();
	quarks_free();
	for (size_t i = 0; i < sizeof(events) / sizeof(*events); ++i) {
		event_remove_handler(events[i], record_event, NULL);
	}
	return EXIT_SUCCESS;
}
