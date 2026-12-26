/* Collect synthetic object arenas and report numeric list and observation state. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "obj-knowledge.h"
#include "obj-list.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "player-timed.h"

enum { SIDE = 9, MAX_INDEX = 14, SEED = 321, TURN = 1234 };
enum { ACTUAL_KIND = 1, GOLD_KIND, UNSEEN_ITEM, UNSEEN_GOLD };

struct fixture {
	struct object actual[MAX_INDEX + 1], memory[MAX_INDEX + 1];
	struct object *actual_slots[MAX_INDEX + 1], *memory_slots[MAX_INDEX + 1];
	struct square actual_grid[SIDE][SIDE], memory_grid[SIDE][SIDE];
	struct square *actual_rows[SIDE], *memory_rows[SIDE];
	bitflag seen[SQUARE_SIZE];
	struct chunk actual_chunk, memory_chunk;
	struct player actor;
	int16_t timed[TMD_MAX];
};

struct item {
	uint16_t remembered_slot, base_slot;
	struct loc real_grid, remembered_grid;
	int real_kind, remembered_kind;
	uint8_t number, known_number, notice;
};

static struct angband_constants constants;
static struct object_kind kinds[5];
static struct feature features[FEAT_GRANITE + 1];

static void setup(struct fixture *f, bool hallucinating, bool unignoring)
{
	static const struct item items[] = {
		{ 1, 1, { 3, 3 }, { 3, 3 }, ACTUAL_KIND, ACTUAL_KIND, 9, 3, 0 },
		{ 2, 12, { 3, 1 }, { 3, 1 }, ACTUAL_KIND, ACTUAL_KIND, 22, 5, 0 },
		{ 3, 3, { 5, 3 }, { 5, 3 }, ACTUAL_KIND, ACTUAL_KIND, 2, 2, 0 },
		{ 4, 4, { 1, 1 }, { 1, 1 }, GOLD_KIND, UNSEEN_GOLD, 8, 8, 0 },
		{ 5, 5, { 1, 2 }, { 1, 2 }, ACTUAL_KIND, ACTUAL_KIND, 7, 7, OBJ_NOTICE_IGNORE },
		{ 6, 6, { 3, 5 }, { 3, 5 }, ACTUAL_KIND, UNSEEN_ITEM, 9, 9, OBJ_NOTICE_IGNORE },
		{ 7, 7, { 3, 5 }, { 3, 5 }, ACTUAL_KIND, ACTUAL_KIND, 4, 4, OBJ_NOTICE_IGNORE },
		{ 8, 8, { 0, 0 }, { 2, 1 }, ACTUAL_KIND, ACTUAL_KIND, 7, 7, OBJ_NOTICE_IMAGINED },
		{ 9, 9, { 2, 6 }, { 0, 0 }, ACTUAL_KIND, ACTUAL_KIND, 1, 1, 0 },
		{ 10, 10, { 6, 6 }, { 6, 6 }, ACTUAL_KIND, ACTUAL_KIND, 6, 6, 0 },
		{ 11, 11, { 2, 4 }, { 2, 4 }, ACTUAL_KIND, ACTUAL_KIND, 1, 0, 0 },
		{ 14, 14, { 7, 7 }, { 7, 7 }, ACTUAL_KIND, ACTUAL_KIND, 1, 1, 0 },
	};
	memset(f, 0, sizeof(*f));
	sqinfo_on(f->seen, SQUARE_SEEN);
	for (int y = 0; y < SIDE; ++y) {
		f->actual_rows[y] = f->actual_grid[y];
		f->memory_rows[y] = f->memory_grid[y];
		for (int x = 0; x < SIDE; ++x) {
			f->actual_grid[y][x].feat = FEAT_FLOOR;
			f->actual_grid[y][x].info = f->seen;
		}
	}
	f->actual_grid[3][4].feat = FEAT_GRANITE;
	f->actual_chunk = (struct chunk){
		.width = SIDE, .height = SIDE, .squares = f->actual_rows,
		.mon_max = 1, .objects = f->actual_slots, .obj_max = MAX_INDEX
	};
	f->memory_chunk = (struct chunk){
		.width = SIDE, .height = SIDE, .squares = f->memory_rows,
		.mon_max = 1, .objects = f->memory_slots, .obj_max = MAX_INDEX
	};
	for (size_t i = 0; i < sizeof(items) / sizeof(*items); ++i) {
		const struct item *item = &items[i];
		struct object *real = &f->actual[item->base_slot];
		struct object *known = &f->memory[item->remembered_slot];
		*real = (struct object){
			.kind = &kinds[item->real_kind], .tval = kinds[item->real_kind].tval,
			.oidx = item->base_slot, .grid = item->real_grid, .number = item->number,
			.known = known
		};
		*known = (struct object){
			.kind = &kinds[item->remembered_kind], .tval = kinds[item->remembered_kind].tval,
			.oidx = item->base_slot, .grid = item->remembered_grid,
			.number = item->known_number, .notice = item->notice
		};
		f->actual_slots[item->base_slot] = real;
		f->memory_slots[item->remembered_slot] = known;
		if (!loc_is_zero(real->grid)) {
			pile_insert_end(&f->actual_grid[real->grid.y][real->grid.x].obj, real);
		}
		if (!loc_is_zero(known->grid)) {
			pile_insert_end(&f->memory_grid[known->grid.y][known->grid.x].obj, known);
		}
	}
	f->actor = (struct player){
		.grid = { 3, 3 }, .cave = &f->memory_chunk, .timed = f->timed, .unignoring = unignoring
	};
	f->timed[TMD_IMAGE] = hallucinating;
	cave = &f->actual_chunk;
	player = &f->actor;
	turn = TURN;
	Rand_quick = true;
	Rand_value = SEED;
}

static void report(const struct fixture *f, const char *label, const object_list_t *list)
{
	static const struct loc grids[] = {
		{ 1, 1 }, { 1, 2 }, { 3, 5 }, { 0, 0 }, { 2, 1 }, { 6, 6 },
		{ 2, 6 }, { 7, 7 }, { 3, 1 }, { 3, 3 }, { 5, 3 }, { 2, 4 },
	};
	unsigned int observed = 0;
	for (size_t i = 0; i < sizeof(grids) / sizeof(*grids); ++i) {
		if (f->memory_grid[grids[i].y][grids[i].x].feat == FEAT_FLOOR) {
			observed |= 1U << i;
		}
	}
	printf("object-list %s %d %" PRId32 " %d:%d %d:%d %d %" PRIu32 " %u",
		label, list->distinct_entries, list->creation_turn, list->total_entries[0],
		list->total_entries[1], list->total_objects[0], list->total_objects[1],
		list->sorted, Rand_value, observed);
	for (size_t i = 0; i < list->entries_size; ++i) {
		const object_list_entry_t *entry = &list->entries[i];
		if (entry->object) {
			printf(" %td:%d:%d:%d:%d", entry->object - f->memory,
				entry->count[0], entry->count[1], entry->dx, entry->dy);
		} else {
			printf(" _");
		}
	}
	puts("");
}

enum mode { COMPLETE, HALLUCINATING, UNIGNORING, FULL, RETAINED };

static void collect(const char *label, size_t capacity, enum mode mode)
{
	struct fixture f;
	object_list_t *list = object_list_new();
	if (!list) abort();
	setup(&f, mode == HALLUCINATING || mode == FULL, mode == UNIGNORING);
	list->entries_size = capacity;
	list->sorted = true;
	if (mode == FULL) {
		list->creation_turn = 77;
		list->distinct_entries = 19;
		list->total_entries[0] = 8;
		list->total_entries[1] = 9;
		list->total_objects[0] = 10;
		list->total_objects[1] = 11;
	} else if (mode == RETAINED) {
		list->entries[1] = (object_list_entry_t){
			.object = &f.memory[1], .count = { UINT16_MAX, 9 }, .dx = -8, .dy = 11
		};
		list->total_entries[0] = UINT16_MAX;
		list->total_entries[1] = 10;
		list->total_objects[0] = UINT16_MAX;
		list->total_objects[1] = 11;
		list->distinct_entries = UINT16_MAX;
	}
	object_list_collect(list);
	report(&f, label, list);
	object_list_free(list);
	cave = NULL;
	player = NULL;
}

static void lifecycle(void)
{
	struct object sentinel = { 0 };
	object_list_init();
	object_list_t *initial = object_list_shared_instance();
	if (!initial) abort();
	object_list_entry_t *entries = initial->entries;
	initial->entries[3].object = &sentinel;
	initial->creation_turn = TURN;
	initial->distinct_entries = 1;
	initial->total_entries[0] = 1;
	initial->total_entries[1] = 2;
	initial->total_objects[0] = 3;
	initial->total_objects[1] = 4;
	initial->sorted = true;
	object_list_t *same = object_list_shared_instance();
	bool reused = same->entries[3].object == &sentinel;
	object_list_reset(same);
	bool reset = same->total_entries[0] == 0 && same->total_entries[1] == 0 &&
		same->total_objects[0] == 0 && same->total_objects[1] == 0 &&
		same->distinct_entries == 0 && same->creation_turn == 0 && !same->sorted;
	for (size_t i = 0; i < same->entries_size; ++i) {
		const object_list_entry_t *entry = &same->entries[i];
		reset = reset && !entry->object && !entry->count[0] && !entry->count[1] &&
			!entry->dx && !entry->dy;
	}
	printf("object-list lifecycle %zu %d %d %d\n", same->entries_size,
		same->entries == entries, reused, reset);
	object_list_reset(NULL);
	object_list_free(NULL);
	object_list_finalize();
}

static void absent_storage(void)
{
	struct fixture f;
	object_list_t list = {
		.creation_turn = 77, .distinct_entries = 19, .total_entries = { 8, 9 },
		.total_objects = { 10, 11 }, .sorted = true
	};
	setup(&f, true, false);
	object_list_reset(&list);
	object_list_collect(&list);
	report(&f, "absent-storage", &list);
	cave = NULL;
	player = NULL;
}

int main(void)
{
	z_info = &constants;
	z_info->max_range = 18;
	z_info->k_max = sizeof(kinds) / sizeof(*kinds);
	f_info = features;
	k_info = kinds;
	flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_PASSABLE);
	flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_PROJECT);
	for (size_t i = 0; i < sizeof(kinds) / sizeof(*kinds); ++i) {
		kinds[i].kidx = i;
		kinds[i].tval = i == GOLD_KIND || i == UNSEEN_GOLD ? TV_GOLD : TV_FLASK;
	}
	unknown_item_kind = &kinds[UNSEEN_ITEM];
	unknown_gold_kind = &kinds[UNSEEN_GOLD];
	collect("complete", 12, COMPLETE);
	collect("hallucinating", 12, HALLUCINATING);
	collect("full", 3, FULL);
	collect("zero-capacity", 0, FULL);
	collect("retained", 12, RETAINED);
	collect("unignoring", 12, UNIGNORING);
	absent_storage();
	lifecycle();
	return EXIT_SUCCESS;
}
