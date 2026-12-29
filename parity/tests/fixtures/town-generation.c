#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"
#include "mon-make.h"
#include "mon-timed.h"
#include "player.h"

static void release_town(struct chunk *town)
{
    wipe_mon_list(town, player);
    cave_free(town);
}

static void print_town(struct chunk *town)
{
    printf("town\t%d\t%d\t%d\t%d\t%u\t%u\t%d\t%u\n",
        town->width, town->height, player->grid.x, player->grid.y,
        player->upkeep->update, player->upkeep->redraw, cave_monster_count(town),
        (unsigned)randint0(100000));
    for (int y = 0; y < town->height; ++y) {
        for (int x = 0; x < town->width; ++x) {
            const struct square *sq = square(town, loc(x, y));
            printf("tile\t%u\t%d\t", (unsigned)sq->feat, sq->mon);
            for (size_t i = 0; i < SQUARE_SIZE; ++i) printf("%02x", (unsigned)sq->info[i]);
            putchar('\n');
        }
    }
    for (int i = 1; i < cave_monster_max(town); ++i) {
        const struct monster *mon = cave_monster(town, i);
        if (!mon->race) continue;
        printf("resident\t%d\t%u\t%d\t%d\t%d\t%d\t%d\t%d\n", i, mon->race->ridx,
            mon->grid.x, mon->grid.y, mon->hp, mon->maxhp, mon->mspeed, mon->m_timed[MON_TMD_SLEEP]);
    }
}

int main(int argc, char **argv)
{
    if (argc != 7) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    const int density = atoi(argv[5]);
    const int distance = atoi(argv[6]);
    const struct cave_profile profile = { .str = { .den = density, .rng = distance } };
    struct dun_data generation = { .profile = &profile };
    dun = &generation;
    state_i = 0;
    Rand_state_init((uint32_t)strtoul(argv[2], NULL, 10));
    Rand_quick = false;
    turn = streq(argv[3], "day") ? 1 : z_info->day_length * 5 + 1;
    const char *reason = NULL;
    struct chunk *town = town_gen(player, 0, 0, &reason);
    if (!town) return 2;
    if (streq(argv[4], "saved")) {
        struct chunk *saved = chunk_write(town);
        saved->name = string_make("Town");
        chunk_list_add(saved);
        release_town(town);
        player->upkeep->update = 0;
        player->upkeep->redraw = 0;
        town = town_gen(player, 0, 0, &reason);
        if (!town || chunk_list_max) return 3;
    }
    print_town(town);
    release_town(town);
    mem_free(chunk_list);
    chunk_list = NULL;
    dun = NULL;
    cleanup_angband();
    return 0;
}
