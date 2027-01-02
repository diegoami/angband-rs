#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"

#define WIDTH 38
#define HEIGHT 24

struct tile_snapshot {
	uint8_t feature;
	bitflag flags[SQUARE_SIZE];
};

static void run_case(int index, uint32_t seed, struct loc lot, int shop, bool blocked)
{
	struct chunk *c = cave_new(HEIGHT, WIDTH);
	const struct loc crossroads = { 18, 11 };
	int west, north, east, south;
	struct tile_snapshot before[HEIGHT][WIDTH];
	get_lot_bounds(crossroads, lot, 6, 4, &west, &north, &east, &south);
	for (int y = 0; y < HEIGHT; y++) {
		for (int x = 0; x < WIDTH; x++) {
			struct loc grid = loc(x, y);
			bool neighbor = ((x == west - 1 || x == east + 1) && y == (north + south) / 2)
				|| ((y == north - 1 || y == south + 1) && x == (west + east) / 2);
			square_set_feat(c, grid, blocked && neighbor ? FEAT_PERM : FEAT_FLOOR);
			if ((x + y) % 3 == 0) sqinfo_on(square(c, grid)->info, SQUARE_WALL_OUTER);
			before[y][x].feature = square(c, grid)->feat;
			memcpy(before[y][x].flags, square(c, grid)->info, SQUARE_SIZE);
		}
	}
	Rand_state_init(seed);
	Rand_quick = false;
	if (shop >= 0) build_store(c, shop, crossroads, lot, 6, 4);
	else build_ruin(c, crossroads, lot, 6, 4);
	printf("%d\t-2\t-2\t%d\t-\n", index, randint0(100000));
	for (int feat = 0; feat < FEAT_MAX; feat++) {
		if (c->feat_count[feat]) printf("%d\t-1\t%d\t%d\t-\n", index, feat, c->feat_count[feat]);
	}
	for (int y = 0; y < HEIGHT; y++) {
		for (int x = 0; x < WIDTH; x++) {
			const struct square *sq = square(c, loc(x, y));
			const struct tile_snapshot *old = &before[y][x];
			if (old->feature == sq->feat && !memcmp(old->flags, sq->info, SQUARE_SIZE)) continue;
			printf("%d\t%d\t%d\t%d\t", index, y, x, sq->feat);
			for (size_t i = 0; i < SQUARE_SIZE; i++) printf("%02x", (unsigned)sq->info[i]);
			putchar('\n');
		}
	}
	cave_free(c);
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	z_info->town_wid = WIDTH;
	z_info->town_hgt = HEIGHT;
	const uint32_t seeds[] = { 1, 17, 101, 2026, 65535 };
	const struct loc lots[] = { {-2,-1}, {2,1}, {-1,-2}, {1,2}, {-1,-1}, {1,-1}, {-1,1}, {1,1},
		{-2,1}, {2,-1}, {-4,-1}, {3,1} };
	puts("case\ty\tx\tvalue\tflags");
	int index = 0;
	for (size_t seed = 0; seed < N_ELEMENTS(seeds); seed++) {
		for (size_t lot = 0; lot < N_ELEMENTS(lots); lot++) {
			for (int blocked = 0; blocked < 2; blocked++) {
				run_case(index++, seeds[seed], lots[lot], lot < 8 ? (int)lot : -1, blocked);
			}
		}
	}
	cleanup_angband();
	return 0;
}
