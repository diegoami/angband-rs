#include <stdio.h>
#include <stdlib.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "player.h"
#include "player-timed.h"
#include "project.h"

enum { SIDE = 16, FLOOR = 1, WALL, PASSABLE_ONLY, PROJECTABLE_ONLY };

enum patch {
	PLAIN, FIRST_WALL, MID_WALL, FINISH_WALL, FINISH_PASSABLE, FINISH_PROJECTABLE,
	BOTH_MID_WALL, KNOWN_MID_WALL, KNOWN_MID_FLOOR, KNOWN_FINISH_FLOOR,
	MID_MONSTER, MID_PLAYER, FINISH_MONSTER, MID_DECOY
};

struct test_case {
	const char *label;
	int x;
	int y;
	int range;
	int flags;
	enum patch patch;
	bool covertracks;
};

static void probe(const struct test_case *test) {
	struct square actual_grid[SIDE][SIDE] = { 0 };
	struct square known_grid[SIDE][SIDE] = { 0 };
	struct square *actual_rows[SIDE];
	struct square *known_rows[SIDE];
	struct chunk actual = { .width = SIDE, .height = SIDE, .squares = actual_rows };
	struct chunk known = { .width = SIDE, .height = SIDE, .squares = known_rows };
	int16_t timed[TMD_MAX] = { 0 };
	struct loc from = loc(6, 6);
	struct loc to = loc(test->x, test->y);
	struct player actor = { .grid = from, .cave = &known, .timed = timed };
	struct loc path[32];
	int count;
	bool reaches;

	for (int y = 0; y < SIDE; ++y) {
		actual_rows[y] = actual_grid[y];
		known_rows[y] = known_grid[y];
		for (int x = 0; x < SIDE; ++x) {
			actual_grid[y][x].feat = FLOOR;
		}
	}
	switch (test->patch) {
		case PLAIN:
			break;
		case FIRST_WALL:
			actual_grid[6][7].feat = WALL;
			break;
		case MID_WALL:
			actual_grid[6][8].feat = WALL;
			break;
		case FINISH_WALL:
			actual_grid[6][10].feat = WALL;
			break;
		case FINISH_PASSABLE:
			actual_grid[6][10].feat = PASSABLE_ONLY;
			break;
		case FINISH_PROJECTABLE:
			actual_grid[6][10].feat = PROJECTABLE_ONLY;
			break;
		case BOTH_MID_WALL:
			actual_grid[6][8].feat = WALL;
			known_grid[6][8].feat = WALL;
			break;
		case KNOWN_MID_WALL:
			known_grid[6][8].feat = WALL;
			break;
		case KNOWN_MID_FLOOR:
			actual_grid[6][8].feat = WALL;
			known_grid[6][8].feat = FLOOR;
			break;
		case KNOWN_FINISH_FLOOR:
			actual_grid[6][10].feat = WALL;
			known_grid[6][10].feat = FLOOR;
			break;
		case MID_MONSTER:
			actual_grid[6][8].mon = 1;
			break;
		case MID_PLAYER:
			actual_grid[6][8].mon = -1;
			break;
		case FINISH_MONSTER:
			actual_grid[6][10].mon = 1;
			break;
		case MID_DECOY:
			actual.decoy = loc(8, 6);
			break;
	}

	z_info->max_range = test->range;
	timed[TMD_COVERTRACKS] = test->covertracks;
	cave = &actual;
	player = &actor;
	for (size_t i = 0; i < sizeof(path) / sizeof(*path); ++i) {
		path[i] = loc(99, 99);
	}
	count = project_path(&actual, path, test->range, from, to, test->flags);
	reaches = projectable(&actual, from, to, test->flags);
	if (count < 0 || (size_t)count > sizeof(path) / sizeof(*path)) {
		abort();
	}
	printf("projection-path %s %d %d", test->label, count, reaches);
	for (int i = 0; i < count; ++i) {
		printf(" %d:%d", path[i].x, path[i].y);
	}
	puts("");
	for (size_t i = count; i < sizeof(path) / sizeof(*path); ++i) {
		if (!loc_eq(path[i], loc(99, 99))) {
			abort();
		}
	}
	player = NULL;
	cave = NULL;
}

int main(void) {
	static struct feature features[5];
	static struct angband_constants constants;
	static const struct test_case cases[] = {
		{ "same-grid", 6, 6, 12, PROJECT_NONE, PLAIN, false },
		{ "east", 10, 6, 12, PROJECT_NONE, PLAIN, false },
		{ "north", 6, 2, 12, PROJECT_NONE, PLAIN, false },
		{ "diagonal-cutoff", 2, 10, 2, PROJECT_NONE, PLAIN, false },
		{ "diagonal-northeast", 9, 3, 12, PROJECT_NONE, PLAIN, false },
		{ "east-slope", 11, 8, 12, PROJECT_NONE, PLAIN, false },
		{ "west-slope", 1, 8, 12, PROJECT_NONE, PLAIN, false },
		{ "south-slope", 8, 11, 12, PROJECT_NONE, PLAIN, false },
		{ "north-slope", 4, 1, 12, PROJECT_NONE, PLAIN, false },
		{ "slope-tie", 9, 5, 12, PROJECT_NONE, PLAIN, false },
		{ "sloped-cutoff", 11, 8, 4, PROJECT_NONE, PLAIN, false },
		{ "through-finish", 8, 6, 4, PROJECT_THRU, PLAIN, false },
		{ "zero-range", 10, 6, 0, PROJECT_NONE, PLAIN, false },
		{ "first-wall", 10, 6, 12, PROJECT_NONE, FIRST_WALL, false },
		{ "wall-finish", 10, 6, 12, PROJECT_NONE, FINISH_WALL, false },
		{ "passable-finish", 10, 6, 12, PROJECT_NONE, FINISH_PASSABLE, false },
		{ "impassable-finish", 10, 6, 12, PROJECT_NONE, FINISH_PROJECTABLE, false },
		{ "through-rock", 10, 6, 12, PROJECT_INFO | PROJECT_ROCK, BOTH_MID_WALL, false },
		{ "known-wall", 10, 6, 12, PROJECT_INFO, KNOWN_MID_WALL, false },
		{ "unknown-wall", 10, 6, 12, PROJECT_INFO, MID_WALL, false },
		{ "wall-believed-floor", 10, 6, 12, PROJECT_INFO, KNOWN_MID_FLOOR, false },
		{ "info-wall-finish", 10, 6, 12, PROJECT_INFO, KNOWN_FINISH_FLOOR, false },
		{ "stop-monster", 10, 6, 12, PROJECT_STOP, MID_MONSTER, false },
		{ "stop-player", 10, 6, 12, PROJECT_STOP, MID_PLAYER, false },
		{ "occupied-finish", 10, 6, 12, PROJECT_STOP, FINISH_MONSTER, false },
		{ "stop-decoy", 10, 6, 12, PROJECT_STOP, MID_DECOY, false },
		{ "ignore-decoy", 10, 6, 12, PROJECT_NONE, MID_DECOY, false },
		{ "short-inactive", 10, 6, 8, PROJECT_SHORT, PLAIN, false },
		{ "short-covertracks", 10, 6, 8, PROJECT_SHORT, PLAIN, true },
		{ "short-finish", 8, 6, 8, PROJECT_SHORT, PLAIN, true },
		{ "short-zero", 7, 6, 3, PROJECT_SHORT, PLAIN, true }
	};
	f_info = features;
	z_info = &constants;
	flag_on(features[FLOOR].flags, TF_SIZE, TF_PASSABLE);
	flag_on(features[FLOOR].flags, TF_SIZE, TF_PROJECT);
	flag_on(features[PASSABLE_ONLY].flags, TF_SIZE, TF_PASSABLE);
	flag_on(features[PROJECTABLE_ONLY].flags, TF_SIZE, TF_PROJECT);
	for (size_t i = 0; i < sizeof(cases) / sizeof(*cases); ++i) {
		probe(&cases[i]);
	}
	return EXIT_SUCCESS;
}
