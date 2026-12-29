#include <inttypes.h>

#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"

static void emit(uint32_t seed, const char *test, int step, bool found,
	struct loc grid)
{
	printf("%" PRIu32 "\t%s\t%d\t%d\t%d\t%d\t%d\n", seed, test, step,
		found, grid.x, grid.y, randint0(10000));
}

static bool target(struct chunk *c, struct loc grid)
{
	return square_in_bounds_fully(c, grid) && grid.x == 2 && grid.y == 3;
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	struct chunk *chunk = cave_new(5, 6);
	for (int y = 0; y < chunk->height; y++) {
		for (int x = 0; x < chunk->width; x++) {
			square_set_feat(chunk, loc(x, y), FEAT_GRANITE);
		}
	}
	square_set_feat(chunk, loc(2, 3), FEAT_FLOOR);
	square_set_feat(chunk, loc(3, 3), FEAT_FLOOR);
	chunk->squares[3][3].mon = 1;

	const uint32_t seeds[] = { 1, 2, 17, 99, 4294967295U };
	puts("seed\tcase\tstep\tfound\tx\ty\tnext_draw");
	for (size_t i = 0; i < N_ELEMENTS(seeds); i++) {
		uint32_t seed = seeds[i];
		Rand_state_init(seed);
		Rand_quick = false;
		int *state = cave_find_init(loc(-1, 1), loc(2, 3));
		for (int step = 0; step < 16; step++) {
			if (step == 3) cave_find_reset(state);
			struct loc grid = loc(99, 99);
			bool found = cave_find_get_grid(&grid, state);
			emit(seed, "walk-reset", step, found, grid);
		}
		mem_free(state);
		state = cave_find_init(loc(1, 2), loc(1, 2));
		struct loc grid = loc(99, 99);
		bool found = cave_find_get_grid(&grid, state);
		emit(seed, "single", 0, found, grid);
		mem_free(state);

		grid = loc(99, 99);
		found = cave_find_in_range(chunk, &grid, loc(3, 2), loc(2, 3), target);
		emit(seed, "reversed", 0, found, grid);
		grid = loc(99, 99);
		found = cave_find_in_range(chunk, &grid, loc(-1, -2), loc(2, 3), target);
		emit(seed, "range-target", 0, found, grid);
		grid = loc(99, 99);
		found = cave_find(chunk, &grid, target);
		emit(seed, "whole-target", 0, found, grid);
		grid = loc(99, 99);
		found = find_empty(chunk, &grid);
		emit(seed, "whole-empty", 0, found, grid);
		grid = loc(99, 99);
		found = find_empty_range(chunk, &grid, loc(3, 2), loc(5, 4));
		emit(seed, "range-full", 0, found, grid);
		grid = loc(99, 99);
		found = find_empty_range(chunk, &grid, loc(1, 2), loc(4, 4));
		emit(seed, "range-empty", 0, found, grid);
		grid = loc(99, 99);
		found = find_nearby_grid(chunk, &grid, loc(0, 0), 2, 3);
		emit(seed, "near-corner", 0, found, grid);
		grid = loc(99, 99);
		found = find_nearby_grid(chunk, &grid, loc(-2, -2), 1, 1);
		emit(seed, "near-outside", 0, found, grid);
	}
	cave_free(chunk);
	cleanup_angband();
	return 0;
}
