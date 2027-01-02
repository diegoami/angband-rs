#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "game-world.h"
#include "init.h"
#include "mon-make.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "player-history.h"
#include "player-timed.h"
#include "z-rand.h"

int main(int argc, char **argv) {
    if (argc != 5) return 1;
    uint32_t seed = strtoul(argv[2], NULL, 10);
    int race_index = atoi(argv[3]);
    int class_index = atoi(argv[4]);
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    const struct player_race *race = player_id2race(race_index);
    const struct player_class *cls = player_id2class(class_index);
    if (!race || !cls) return 2;
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    player->opts.opt[OPT_birth_start_kit] = true;
    player->opts.opt[OPT_birth_know_runes] = false;
    player->opts.opt[OPT_birth_know_flavors] = false;
    seed_randart = 0;
    Rand_value = 0;
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    if (!player_make_simple(race->name, cls->name, "M6Fixture")) return 3;
    player->upkeep->autosave = false;
    prepare_next_level(player);
    printf("state\t%ld\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%s\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u\n",
        (long)turn, player->grid.x, player->grid.y, cave->width, cave->height,
        cave->depth, cave->obj_max, player->cave->obj_max, cave->name ? cave->name : "-",
        player->cave->depth, cave_monster_count(cave), character_dungeon,
        player->noise_grid.x, player->noise_grid.y, player->upkeep->notice,
        player->upkeep->update, player->upkeep->redraw);
    for (struct connector *join = cave->join; join; join = join->next) {
        printf("join\t%d\t%d\t%d\t", join->grid.x, join->grid.y, join->feat);
        for (size_t j = 0; j < SQUARE_SIZE; ++j) printf("%02x", (unsigned)join->info[j]);
        putchar('\n');
    }
    for (int known = 0; known < 2; ++known) {
        struct chunk *chunk = known ? player->cave : cave;
        for (int y = 0; y < chunk->height; ++y) {
            for (int x = 0; x < chunk->width; ++x) {
                const struct square *tile = square(chunk, loc(x, y));
                printf("tile\t%d\t%d\t%d\t%d\t%d\t%d\t", known, x, y, tile->feat, tile->mon, tile->light);
                for (size_t j = 0; j < SQUARE_SIZE; ++j) printf("%02x", (unsigned)tile->info[j]);
                putchar('\n');
            }
        }
    }
    printf("rng\t%u\n", (unsigned)randint0(100000));
    cleanup_angband();
    return 0;
}
