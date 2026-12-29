#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"

static void capture(struct chunk *c, int step)
{
	for (int y = 0; y < c->height; y++) {
		for (int x = 0; x < c->width; x++) {
			const struct square *sq = square(c, loc(x, y));
			printf("%d\t%d\t%d\t%d\t", step, y, x, sq->feat);
			for (size_t i = 0; i < SQUARE_SIZE; i++) printf("%02x", (unsigned)sq->info[i]);
			putchar('\n');
		}
	}
	for (int i = 0; i < FEAT_MAX; i++) {
		printf("%d\t-1\t%d\t%d\t-\n", step, i, c->feat_count[i]);
	}
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	struct chunk *c = cave_new(7, 8);
	for (int y = 0; y < c->height; y++)
		for (int x = 0; x < c->width; x++)
			square_set_feat(c, loc(x, y), FEAT_FLOOR);
	square_set_feat(c, loc(1, 1), FEAT_PERM);
	square_set_feat(c, loc(1, 4), FEAT_PERM);
	sqinfo_on(square(c, loc(3, 3))->info, SQUARE_WALL_OUTER);

	puts("step\ty\tx\tvalue\tflags_hex");
	capture(c, 0);
	draw_rectangle(c, 1, 1, 4, 6, FEAT_GRANITE, SQUARE_MARK, false);
	capture(c, 1);
	fill_rectangle(c, 2, 2, 4, 4, FEAT_LAVA, SQUARE_ROOM);
	capture(c, 2);
	draw_rectangle(c, 1, 1, 4, 1, FEAT_FLOOR, SQUARE_NONE, true);
	capture(c, 3);
	draw_rectangle(c, 3, 2, 3, 6, FEAT_PERM, SQUARE_NO_STAIRS, true);
	capture(c, 4);
	generate_mark(c, 0, 0, 6, 7, SQUARE_GLOW);
	capture(c, 5);
	cave_free(c);
	cleanup_angband();
	return 0;
}
