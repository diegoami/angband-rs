#include "angband.h"
#include "datafile.h"
#include "init.h"
#include "obj-init.h"
#include "obj-randart.h"
#include "player.h"
#include "z-file.h"

#include <inttypes.h>

int main(int argc, char **argv)
{
    static const uint32_t seeds[] = {1, UINT32_C(0x5a17)};
    struct player_class *fixture_class;
    char log_path[1024];
    size_t s;

    if (argc != 3) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;
    init_angband();
    for (fixture_class = classes; fixture_class; fixture_class = fixture_class->next) {
        if (streq(fixture_class->name, "Warrior")) break;
    }
    if (!fixture_class) return 3;
    player->class = fixture_class;
    state_i = 0;
    Rand_value = seeds[1];
    Rand_state_init(seeds[1]);
    Rand_quick = false;

    path_build(log_path, sizeof(log_path), ANGBAND_DIR_USER, "randart.log");
    for (s = 0; s < N_ELEMENTS(seeds); ++s) {
        char name[64], to[1024];
        if (s) {
            cleanup_parser(&artifact_parser);
            if (run_parser(&artifact_parser)) return 4;
        }
        do_randart(seeds[s], true);
        if (Rand_quick) return 5;
        printf("%" PRIu32 "\t%" PRIu32 "\n", seeds[s], Rand_value);
        if (snprintf(name, sizeof(name), "c-%" PRIu32 ".log", seeds[s]) < 0) return 6;
        path_build(to, sizeof(to), argv[2], name);
        if (!file_move(log_path, to)) return 7;
    }
    cleanup_angband();
    return 0;
}
