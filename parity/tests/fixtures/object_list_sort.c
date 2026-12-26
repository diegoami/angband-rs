/* Report pinned sort traversal, record order and synthetic map effects. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "obj-knowledge.h"
#include "obj-list.h"
#include "obj-tval.h"
#include "player-timed.h"

enum { SIDE = 9, LAST_REAL_SLOT = 17, CASE_MAX = 73 };
enum { NORMAL = 1, UNAWARE, WORTHLESS, UNSEEN_ITEM, UNSEEN_GOLD };

struct fixture {
	struct object actual[LAST_REAL_SLOT + 1], memory[LAST_REAL_SLOT + 1];
	struct object *actual_slots[LAST_REAL_SLOT + 1], *memory_slots[LAST_REAL_SLOT + 1];
	struct square actual_grid[SIDE][SIDE], memory_grid[SIDE][SIDE];
	struct square *actual_rows[SIDE], *memory_rows[SIDE];
	bitflag seen[SQUARE_SIZE];
	struct chunk actual_chunk, memory_chunk;
	struct player actor;
	int16_t timed[TMD_MAX];
};

static struct angband_constants constants;
static struct object_kind kinds[UNSEEN_GOLD + 1];
static struct feature features[FEAT_PERM + 1];
static struct artifact artifact;
static const char *trace_label;
static struct fixture *map_fixture;
static int ordinal;

static void report_list(const char *label, const object_list_t *list)
{
	printf("object-list-sort list-%s %d", label, list->sorted);
	for (size_t i = 0; i < list->entries_size; ++i) {
		const object_list_entry_t *entry = &list->entries[i];
		printf(" %d:%d:%d", entry->count[0], entry->dx, entry->dy);
	}
	puts("");
}

static int trace_compare(const void *va, const void *vb)
{
	const object_list_entry_t *a = va;
	const object_list_entry_t *b = vb;
	int result = (a->dx > b->dx) - (a->dx < b->dx);
	printf("object-list-sort trace-%s %d %d %d %d\n",
		trace_label, ordinal++, a->count[0], b->count[0], result);
	return result;
}

static void callback_sort(const char *label, const int16_t *keys, size_t count, bool sorted)
{
	object_list_entry_t entries[CASE_MAX + 1] = { { 0 } };
	object_list_t list = {
		.entries = entries, .entries_size = count + 1,
		.distinct_entries = count, .sorted = sorted
	};
	for (size_t i = 0; i < count; ++i) {
		entries[i].count[0] = i + 1;
		entries[i].dx = keys[i];
		entries[i].dy = -(int16_t)i;
	}
	entries[count] = (object_list_entry_t){ .count = { 999, 0 }, .dx = -100, .dy = 100 };
	ordinal = 0;
	trace_label = label;
	object_list_sort(&list, trace_compare);
	report_list(label, &list);
}

static void setup(struct fixture *f)
{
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
	f->memory_grid[1][2].feat = FEAT_PERM;
	f->actual_chunk = (struct chunk){
		.width = SIDE, .height = SIDE, .squares = f->actual_rows,
		.mon_max = 1, .objects = f->actual_slots, .obj_max = LAST_REAL_SLOT
	};
	f->memory_chunk = (struct chunk){
		.width = SIDE, .height = SIDE, .squares = f->memory_rows,
		.mon_max = 1, .objects = f->memory_slots, .obj_max = LAST_REAL_SLOT
	};
	for (int i = 1; i <= 7; ++i) {
		int real_index = i + 10;
		int actual_kind = i == 2 ? UNAWARE : (i == 6 ? WORTHLESS : NORMAL);
		int known_kind = i == 1 ? UNSEEN_ITEM : actual_kind;
		int known_y = i == 1 ? 1 : 2;
		struct object *actual = &f->actual[real_index];
		struct object *memory = &f->memory[i];
		*memory = (struct object){
			.kind = &kinds[known_kind], .tval = kinds[known_kind].tval,
			.oidx = real_index, .grid = { i, known_y }, .number = 1,
			.artifact = i == 5 ? &artifact : NULL
		};
		f->memory_slots[i] = memory;
		f->memory_grid[known_y][i].obj = memory;
		if (i != 7) {
			*actual = (struct object){
				.kind = &kinds[actual_kind], .tval = kinds[actual_kind].tval,
				.oidx = real_index, .grid = { i, 1 }, .number = 1,
				.artifact = i == 5 ? &artifact : NULL, .known = memory
			};
			f->actual_slots[real_index] = actual;
			f->actual_grid[1][i].obj = actual;
		}
	}
	f->actor = (struct player){ .cave = &f->memory_chunk, .timed = f->timed };
	f->timed[TMD_IMAGE] = 1;
	cave = &f->actual_chunk;
	player = &f->actor;
	Rand_quick = true;
	Rand_value = 0;
}

static unsigned int mask_observed(const struct fixture *f)
{
	unsigned int observed = 0;
	for (int x = 1; x <= 6; ++x) {
		if (f->memory_grid[1][x].feat == FEAT_FLOOR) observed |= 1U << (x - 1);
	}
	return observed;
}

static object_list_entry_t list_entry(struct fixture *f, int index)
{
	static const struct loc offsets[] = {
		{ 0, 0 }, { 0, 1 }, { 3, 2 }, { 4, 1 }, { -1, 2 }, { 5, 5 }, { 2, 2 }, { 0, 0 }
	};
	return (object_list_entry_t){
		.object = &f->memory[index], .count = { index, 0 },
		.dx = offsets[index].x, .dy = offsets[index].y
	};
}

static void standard_comparison(const char *label, int a_index, int b_index, bool tie)
{
	struct fixture f;
	setup(&f);
	object_list_entry_t a = list_entry(&f, a_index);
	object_list_entry_t b = list_entry(&f, b_index);
	if (tie) {
		b.dx = -4;
		b.dy = -1;
	}
	int result = object_list_standard_compare(&a, &b);
	printf("object-list-sort compare-%s %d %" PRIu32 " %u\n",
		label, result, Rand_value, mask_observed(&f));
	cave = NULL;
	player = NULL;
}

static int trace_observations(const void *va, const void *vb)
{
	const object_list_entry_t *a = va;
	const object_list_entry_t *b = vb;
	uint32_t before = Rand_value;
	int result = object_list_standard_compare(a, b);
	printf("object-list-sort map-visit %d %d %d %d %" PRIu32 " %" PRIu32 " %u\n",
		ordinal++, a->count[0], b->count[0], result, before, Rand_value, mask_observed(map_fixture));
	return result;
}

static void standard_sort(void)
{
	struct fixture f;
	object_list_entry_t entries[6];
	object_list_t list = { .entries = entries, .entries_size = 6, .distinct_entries = 6 };
	setup(&f);
	for (int i = 0; i < 6; ++i) entries[i] = list_entry(&f, i + 1);
	map_fixture = &f;
	ordinal = 0;
	object_list_sort(&list, trace_observations);
	report_list("standard", &list);
	map_fixture = NULL;
	cave = NULL;
	player = NULL;
}

static void display_attributes(void)
{
	static const int indices[] = { 1, 2, 3, 5, 6 };
	for (size_t i = 0; i < N_ELEMENTS(indices); ++i) {
		struct fixture f;
		int index = indices[i];
		setup(&f);
		object_list_entry_t entry = list_entry(&f, index);
		uint8_t attr = object_list_entry_line_attribute(&entry);
		printf("object-list-display attribute-%d %u %" PRIu32 " %u\n",
			index, attr, Rand_value, mask_observed(&f));
		cave = NULL;
		player = NULL;
	}
}

static void display_name(const char *label, object_list_entry_t *entry, size_t size)
{
	char buffer[24];
	object_list_format_name(entry, buffer, size);
	printf("object-list-display name-%s ", label);
	for (const unsigned char *p = (const unsigned char *)buffer; *p; ++p) {
		printf("%02x", *p);
	}
	puts("");
}

static void display_names(void)
{
	struct fixture f;
	setup(&f);
	object_list_entry_t entry = list_entry(&f, 3);
	entry.count[0] = 1;
	entry.count[1] = 1234;
	kinds[NORMAL].name = "& Sample Flask~";
	f.actor.grid = loc(3, 2);
	display_name("article", &entry, 24);
	f.actor.grid = loc(1, 2);
	display_name("distant-count", &entry, 24);
	display_name("short-buffer", &entry, 9);
	kinds[NORMAL].name = "Sample Guard~";
	kinds[NORMAL].tval = TV_HARD_ARMOR;
	f.actual[13].tval = TV_HARD_ARMOR;
	f.memory[3].tval = TV_HARD_ARMOR;
	f.actor.grid = loc(3, 2);
	display_name("singular-armor", &entry, 24);
	cave = NULL;
	player = NULL;
}

int main(void)
{
	static const int16_t ascending[] = { -3, -2, -1, 0, 1, 2, 3 };
	static const int16_t descending[] = { 7, 6, 5, 4, 3, 2, 1, 0 };
	static const int16_t equal[] = { 4, 4, 4, 4, 4, 4, 4 };
	static const int16_t mixed[] = { 0, -4, 3, 2, -4, 3, 2, 1, 0 };
	static const int16_t single[] = { 1 };
	static const int16_t sorted[] = { 3, 2, 1 };
	int16_t large[CASE_MAX];
	object_list_t unallocated = { .distinct_entries = 2 };
	for (int i = 0; i < CASE_MAX; ++i) large[i] = (i * 13 + 19) % 17 - 8;
	callback_sort("ascending", ascending, 7, false);
	callback_sort("reversed", descending, 8, false);
	callback_sort("equal", equal, 7, false);
	callback_sort("mixed", mixed, 9, false);
	callback_sort("large", large, CASE_MAX, false);
	callback_sort("empty", NULL, 0, false);
	callback_sort("single", single, 1, false);
	callback_sort("sorted", sorted, 3, true);

	trace_label = "absent";
	object_list_sort(NULL, trace_compare);
	object_list_sort(&unallocated, trace_compare);
	report_list("unallocated", &unallocated);

	z_info = &constants;
	z_info->k_max = UNSEEN_GOLD + 1;
	k_info = kinds;
	f_info = features;
	for (size_t i = 0; i <= UNSEEN_GOLD; ++i) {
		kinds[i].kidx = i;
		kinds[i].tval = i == WORTHLESS ? TV_POTION : (i == UNSEEN_GOLD ? TV_GOLD : TV_FLASK);
		kinds[i].cost = i != WORTHLESS;
		kinds[i].aware = i != UNAWARE;
	}
	unknown_item_kind = &kinds[UNSEEN_ITEM];
	unknown_gold_kind = &kinds[UNSEEN_GOLD];
	standard_comparison("forward", 1, 2, false);
	standard_comparison("reverse", 2, 1, false);
	standard_comparison("missing", 2, 7, false);
	standard_comparison("near", 3, 4, false);
	standard_comparison("tie", 3, 4, true);
	standard_sort();
	display_attributes();
	display_names();
	return EXIT_SUCCESS;
}
