#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "player.h"
#include "player-timed.h"

static void emit(int step)
{
	for (int y = 0; y < cave->height; y++) {
		for (int x = 0; x < cave->width; x++) {
			printf("%d\t%d\t%d\t%u\t%d\t%d\t%u\n", step, x, y,
				cave->noise.grids[y][x], player->noise_grid.x,
				player->noise_grid.y, player->noise_falloff);
		}
	}
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	cave = cave_new(7, 9);
	for (int y = 0; y < cave->height; y++) {
		for (int x = 0; x < cave->width; x++) {
			bool edge = x == 0 || y == 0 || x == cave->width - 1 || y == cave->height - 1;
			int feature = edge ? FEAT_PERM : (x == 4 && y != 5 ? FEAT_GRANITE : FEAT_FLOOR);
			square_set_feat(cave, loc(x, y), feature);
			cave->noise.grids[y][x] = edge ? 77 : 88;
		}
	}
	player->grid = loc(2, 1);
	z_info->max_hearing = 20;
	puts("step\tx\ty\tnoise\tsource_x\tsource_y\tfalloff");
	make_noise(player, NULL, NULL);
	emit(0);
	player->timed[TMD_COVERTRACKS] = 50;
	make_noise(player, NULL, NULL);
	emit(1);
	struct loc origin = loc(6, 2);
	uint16_t increment = 2;
	make_noise(player, &origin, &increment);
	emit(2);
	z_info->max_hearing = 2;
	make_noise(player, &origin, &increment);
	emit(3);
	forget_noise();
	emit(4);
	cave_free(cave);
	cave = NULL;
	cleanup_angband();
	return 0;
}
