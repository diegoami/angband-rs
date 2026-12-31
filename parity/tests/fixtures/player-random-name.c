#include "angband.h"
#include "init.h"
#include "player.h"
#include "randname.h"
#include "z-file.h"
#include <inttypes.h>

static void seed_rng(uint32_t seed)
{
    state_i = 0;
    Rand_value = seed;
    Rand_state_init(seed);
    Rand_quick = false;
}

static void capture(const char *scenario, unsigned turn, uint32_t seed,
    size_t buflen)
{
    unsigned char buffer[25];
    size_t i;
    size_t n;
    memset(buffer, 0xA5, sizeof(buffer));
    n = player_random_name((char *)buffer, buflen);
    printf("%s\t%u\t%" PRIu32 "\t%zu\t%zu\t", scenario, turn, seed,
        buflen, n);
    for (i = 0; i < sizeof(buffer); ++i) printf("%02x", (unsigned)buffer[i]);
    printf("\t%d\n", randint0(1000000));
}

int main(int argc, char **argv)
{
    static const char *names_a[] = {"aerin", "aerwen", "Elda", "Aragorn",
        "ELENORIA", "gilraen", "gildor", "haldir", "elros", NULL};
    static const char *names_b[] = {"obar", "obaren", "obarian", "orona", NULL};
    static const char *scroll[] = {"torin", "tofig", NULL};
    const char ***stock;
    const char **sections_a[RANDNAME_NUM_TYPES] = {NULL, names_a, scroll};
    const char **sections_b[RANDNAME_NUM_TYPES] = {NULL, names_b, scroll};
    static const uint32_t seeds[] = {1, 7, 85, 235, 23063, 928880};
    static const size_t sizes[] = {9, 10, 12, 16, 24, 25};
    char scroll_buffer[10];
    unsigned i;

    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;
    init_angband();
    stock = name_sections;
    puts("scenario\tturn\tseed\tbuflen\tlength\tbuffer_hex\tnext_rng");
    for (i = 0; i < N_ELEMENTS(seeds); ++i) {
        seed_rng(seeds[i]);
        capture("stock", i, seeds[i], sizes[i]);
    }

    name_sections = sections_a;
    seed_rng(99);
    randname_make(RANDNAME_SCROLL, 4, 8, scroll_buffer, sizeof(scroll_buffer),
        name_sections);
    for (i = 0; i < 10; ++i) capture("section-a", i, 99, sizes[i % 6]);
    name_sections = sections_b;
    for (i = 0; i < 5; ++i) capture("same-type-cache", i, 99, sizes[i]);
    randname_make(RANDNAME_SCROLL, 4, 8, scroll_buffer, sizeof(scroll_buffer),
        name_sections);
    for (i = 0; i < 5; ++i) capture("cache-replaced", i, 99, sizes[i]);

    name_sections = stock;
    cleanup_angband();
    return 0;
}
