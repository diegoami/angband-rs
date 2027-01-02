#include "angband.h"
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

static const char *output_path;
static int player_dump_sequence;
static FILE *numbered_dump(const char *stem, int *sequence) {
    FILE *out = fopen(output_path, "w");
    if (!out) quit("Cannot open stock birth snapshot");
    return out;
}
static void oracle_fail(const char *message) { quit(message); }
static void dump_player_command(void);

int main(int argc, char **argv) {
    if (argc != 6) return 1;
    output_path = argv[2];
    uint32_t seed = strtoul(argv[3], NULL, 10);
    int race_index = atoi(argv[4]);
    int class_index = atoi(argv[5]);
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
    dump_player_command();
    cleanup_angband();
    return 0;
}
