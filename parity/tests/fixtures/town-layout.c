#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"
#include "player.h"
#include "player-util.h"

/* PINNED_TOWN_ROUTINES */

static void print_run(const struct square *square, int count)
{
    printf("%d:%u:%d:", count, square->feat, square->mon);
    for (size_t i = 0; i < SQUARE_SIZE; ++i) printf("%02x", (unsigned)square->info[i]);
}

static void capture(uint32_t seed)
{
    const struct cave_profile profile = { .str = {
        .den = FIXTURE_STREAMER_DEN, .rng = FIXTURE_STREAMER_RANGE,
    } };
    struct dun_data generation = { .profile = &profile };
    dun = &generation;
    struct chunk *c = cave_new(z_info->town_hgt, z_info->town_wid);
    Rand_quick = false;
    Rand_state_init(seed);
    town_gen_layout(c, player);
    printf("%u\t%d\t%d\t%d\t%d\t%d\t", seed, c->width, c->height,
        player->grid.x, player->grid.y, randint0(100000));
    const struct square *previous = square(c, loc(0, 0));
    int count = 0;
    for (int y = 0; y < c->height; ++y) {
        for (int x = 0; x < c->width; ++x) {
            const struct square *sq = square(c, loc(x, y));
            if (sq->feat != previous->feat || sq->mon != previous->mon ||
                    memcmp(sq->info, previous->info, SQUARE_SIZE)) {
                print_run(previous, count);
                putchar(',');
                previous = sq;
                count = 0;
            }
            ++count;
        }
    }
    print_run(previous, count);
    putchar('\n');
    cave_free(c);
    dun = NULL;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    const uint32_t seeds[] = { 1, 17, 101, 2026, 65535, 0, 2, 42, 12345, 2176463952U };
    puts("seed\twidth\theight\tplayer_x\tplayer_y\tnext_rng\truns");
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) capture(seeds[i]);
    cleanup_angband();
    return 0;
}
