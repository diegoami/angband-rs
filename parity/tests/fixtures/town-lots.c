#include "angband.h"
#include "cave.h"
#include "init.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	z_info->town_hgt = 20;
	z_info->town_wid = 30;
	struct chunk *c = cave_new(z_info->town_hgt, z_info->town_wid);
	struct loc crossroads = loc(15, 10);

	puts("mode\tx\ty\twest\tnorth\teast\tsouth\tclear\tshop");
	for (int mode = 0; mode < 3; mode++) {
		for (int y = 0; y < c->height; y++)
			for (int x = 0; x < c->width; x++)
				square_set_feat(c, loc(x, y), FEAT_FLOOR);
		if (mode == 1) square_set_feat(c, loc(10, 7), FEAT_GRANITE);
		if (mode == 2) square_set_feat(c, loc(17, 12), FEAT_STORE_GENERAL);
		for (int y = -4; y <= 4; y++) {
			for (int x = -4; x <= 4; x++) {
				struct loc lot = loc(x, y);
				int west, north, east, south;
				get_lot_bounds(crossroads, lot, 6, 4, &west, &north, &east, &south);
				printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n",
					mode, x, y, west, north, east, south,
					lot_is_clear(c, crossroads, lot, 6, 4),
					lot_has_shop(c, crossroads, lot, 6, 4));
			}
		}
	}
	cave_free(c);
	cleanup_angband();
	return 0;
}
