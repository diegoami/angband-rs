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

static void run_case(int index, uint32_t seed, int feat, int chance, int density, int spread)
{
	struct cave_profile profile = { .str = { .den = density, .rng = spread } };
	struct dun_data generation = { .profile = &profile };
	dun = &generation;
	struct chunk *c = cave_new(HEIGHT, WIDTH);
	struct tile_snapshot before[HEIGHT][WIDTH];
	for (int y = 0; y < HEIGHT; y++) {
		for (int x = 0; x < WIDTH; x++) {
			struct loc grid = loc(x, y);
			bool edge = !x || !y || x == WIDTH - 1 || y == HEIGHT - 1;
			int feature = edge ? FEAT_PERM : ((x + 2 * y) % 13 == 0 ? FEAT_SECRET :
				((y == 8 || x % 9 == 0) ? FEAT_FLOOR : FEAT_GRANITE));
			square_set_feat(c, grid, feature);
			if ((x + y) % 3 == 0) sqinfo_on(square(c, grid)->info, SQUARE_WALL_OUTER);
			before[y][x].feature = square(c, grid)->feat;
			memcpy(before[y][x].flags, square(c, grid)->info, SQUARE_SIZE);
		}
	}
	Rand_state_init(seed);
	Rand_quick = false;
	build_streamer(c, feat, chance);
	printf("%d\t-2\t-2\t%d\t-\n", index, randint0(100000));
	for (int terrain = 0; terrain < FEAT_MAX; terrain++) {
		if (c->feat_count[terrain]) printf("%d\t-1\t%d\t%d\t-\n", index, terrain, c->feat_count[terrain]);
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
	dun = NULL;
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	const uint32_t seeds[] = { 1, 17, 101, 2026, 65535 };
	const int kinds[][2] = { { FEAT_LAVA, 0 }, { FEAT_MAGMA, 3 }, { FEAT_QUARTZ, 1 } };
	const int profiles[][2] = { { 1, 0 }, { 1, 1 }, { 3, 2 }, { 7, 3 } };
	int index = 0;
	puts("case\ty\tx\tvalue\tflags");
	for (size_t seed = 0; seed < N_ELEMENTS(seeds); seed++) {
		for (size_t kind = 0; kind < N_ELEMENTS(kinds); kind++) {
			for (size_t profile = 0; profile < N_ELEMENTS(profiles); profile++) {
				run_case(index++, seeds[seed], kinds[kind][0], kinds[kind][1],
					profiles[profile][0], profiles[profile][1]);
			}
		}
	}
	cleanup_angband();
	return 0;
}
