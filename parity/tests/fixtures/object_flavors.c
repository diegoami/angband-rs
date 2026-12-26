/* Capture numeric flavor-assignment evidence from the pinned data tables. */
#include <inttypes.h>

#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "obj-util.h"
#include "object.h"
#include "player.h"

static uint64_t mix(uint64_t hash, uint32_t value)
{
    return (hash ^ value) * UINT64_C(0x100000001b3);
}

int main(int argc, char **argv)
{
    uint64_t kinds = UINT64_C(0xcbf29ce484222325);
    uint64_t descriptors = UINT64_C(0xcbf29ce484222325);
    size_t flavored = 0, listed = 0;
    struct flavor *f;
    int i;

    if (argc != 4) return 2;
    init_file_paths(argv[1], argv[1], argv[1]);
    if (!init_angband()) return 1;

    seed_flavor = (uint32_t) strtoul(argv[2], NULL, 0);
    OPT(player, birth_randarts) = streq(argv[3], "randomize-fixed");
    turn = 1;
    flavor_init();

    for (i = 0; i < z_info->k_max; ++i) {
        const struct object_kind *kind = &k_info[i];
        kinds = mix(kinds, kind->kidx);
        kinds = mix(kinds, kind->flavor ? kind->flavor->fidx : UINT32_MAX);
        kinds = mix(kinds, kind->aware);
        if (kind->flavor) ++flavored;
    }
    for (f = flavors; f; f = f->next) {
        const unsigned char *text = (const unsigned char *) f->text;
        descriptors = mix(descriptors, f->fidx);
        descriptors = mix(descriptors, f->tval);
        descriptors = mix(descriptors, f->sval);
        if (text) {
            for (; *text; ++text) descriptors = mix(descriptors, *text);
        }
        descriptors = mix(descriptors, 0);
        ++listed;
    }
    printf("%" PRIu32 " %zu %016" PRIx64 " %zu %016" PRIx64 " %" PRIu32 "\n",
        seed_flavor, flavored, kinds, listed, descriptors, Rand_value);
    return 0;
}
