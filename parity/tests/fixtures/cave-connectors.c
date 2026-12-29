#undef NDEBUG

#include "angband.h"
#include "cave.h"
#include "obj-pile.h"
#include "player.h"
#include "trap.h"

#define NODE_COUNT 5

static uintptr_t nodes[NODE_COUNT];
static uintptr_t flags[NODE_COUNT];
static uintptr_t chunk_address;
static bool chunk_released;

static void record_free(void *allocation)
{
	if (allocation) {
		uintptr_t address = (uintptr_t)allocation;
		for (size_t i = 0; i < NODE_COUNT; ++i) {
			if (flags[i] == address) flags[i] = 0;
			if (nodes[i] == address) {
				assert(!flags[i]);
				nodes[i] = 0;
			}
		}
		if (address == chunk_address) chunk_released = true;
	}
	mem_free(allocation);
}

#define mem_free record_free
#define cave_connectors_free probe_cave_connectors_free
#define cave_free probe_cave_free
/* CAPTURED_CAVE_C */
#undef cave_free
#undef cave_connectors_free
#undef mem_free

static void capture(int route, int head, const int next[NODE_COUNT])
{
	struct connector *chain[NODE_COUNT + 1] = { NULL };
	for (int i = 1; i <= NODE_COUNT; ++i) {
		chain[i] = mem_zalloc(sizeof(*chain[i]));
		chain[i]->info = mem_zalloc(SQUARE_SIZE * sizeof(*chain[i]->info));
		nodes[i - 1] = (uintptr_t)chain[i];
		flags[i - 1] = (uintptr_t)chain[i]->info;
	}
	for (int i = 1; i <= NODE_COUNT; ++i) chain[i]->next = chain[next[i - 1]];

	chunk_address = 0;
	chunk_released = false;
	if (route) {
		struct chunk *chunk = mem_zalloc(sizeof(*chunk));
		chunk_address = (uintptr_t)chunk;
		chunk->join = chain[head];
		probe_cave_free(chunk);
	} else {
		probe_cave_connectors_free(chain[head]);
	}

	unsigned remaining = 0;
	for (int i = 0; i < NODE_COUNT; ++i) {
		assert((nodes[i] == 0) == (flags[i] == 0));
		if (nodes[i]) {
			remaining |= 1U << i;
			mem_free(chain[i + 1]->info);
			mem_free(chain[i + 1]);
		}
	}
	printf("%d\t%d\t", route, head);
	for (int i = 0; i < NODE_COUNT; ++i) printf("%d", next[i]);
	printf("\t%u\t%d\n", remaining, chunk_released);
}

int main(void)
{
	static const struct {
		int head;
		int next[NODE_COUNT];
	} cases[] = {
		{ 0, { 4, 3, 0, 0, 0 } },
		{ 1, { 0, 5, 0, 3, 0 } },
		{ 3, { 0, 0, 5, 0, 2 } },
		{ 5, { 4, 3, 0, 0, 1 } },
		{ 4, { 0, 3, 1, 5, 2 } },
		{ 2, { 3, 4, 0, 0, 0 } },
	};
	for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
		for (int route = 0; route <= 1; ++route) {
			capture(route, cases[i].head, cases[i].next);
		}
	}
	return 0;
}
