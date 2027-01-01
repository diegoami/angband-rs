#include "angband.h"
#include "datafile.h"
#include "init.h"
#include "obj-init.h"
#include "obj-randart.h"
#include "player.h"
#include "z-file.h"
#include "z-virt.h"

#include <inttypes.h>

int main(int argc, char **argv)
{
    /* Match engine/frontend/vec_obj.c:seed_fixture and capture_randart. */
    static const uint32_t seeds[] = {1, UINT32_C(0x5a17)};
    struct player_class *fixture_class;
    size_t s;

    if (argc != 2) return 1;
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

    puts("seed\tid\tdescription");
    for (s = 0; s < N_ELEMENTS(seeds); ++s) {
        char **original_names;
        int i;
        if (s) {
            cleanup_parser(&artifact_parser);
            if (run_parser(&artifact_parser)) return 4;
        }
        original_names = mem_zalloc(z_info->a_max * sizeof(*original_names));
        for (i = 1; i < z_info->a_max; ++i) {
            original_names[i] = string_make(a_info[i].name);
        }
        do_randart(seeds[s], false);
        for (i = 1; i < z_info->a_max; ++i) {
            const struct artifact *art = &a_info[i];
            const unsigned char *byte = (const unsigned char *)art->text;
            if (!art->name) continue;
            printf("%" PRIu32 "\t%d\t", seeds[s], i);
            if (original_names[i] && streq(art->name, original_names[i])) {
                fputs("retained", stdout);
            } else if (byte) {
                fputs("hex:", stdout);
                for (; *byte; ++byte) printf("%02x", (unsigned)*byte);
            } else {
                putchar('-');
            }
            putchar('\n');
        }
        for (i = 1; i < z_info->a_max; ++i) {
            string_free(original_names[i]);
        }
        mem_free(original_names);
    }
    cleanup_angband();
    return 0;
}
