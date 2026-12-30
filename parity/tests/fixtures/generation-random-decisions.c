#include "angband.h"
#include "cave.h"
#include "init.h"
#include "z-rand.h"

/* PINNED_GENERATION_DECISIONS */

static void labyrinth(unsigned int seed, int depth)
{
    bool allowed;
    unsigned int next;
    Rand_value = seed;
    allowed = labyrinth_check(depth);
    next = randint0(100000);
    printf("L\t%u\t%d\t%d\t%u\n", seed, depth, allowed, next);
}

static void feeling(unsigned int seed, int mode, int count)
{
    struct chunk *c = cave_new(5, 7);
    unsigned int next;
    int x, y;

    z_info->feeling_total = count;
    c->feeling_squares = 4;
    Rand_value = seed;
    for (y = 0; y < c->height; ++y) {
        for (x = 0; x < c->width; ++x) {
            if (mode == 3 || (mode == 2 && x == 2 && y == 3)) {
                c->squares[y][x].feat = FEAT_FLOOR;
            } else if (mode == 1 && (x + y) % 4 == 0) {
                c->squares[y][x].feat = FEAT_LAVA;
            } else if (mode == 1 && (x + y) % 3 == 0) {
                c->squares[y][x].feat = FEAT_FLOOR;
            } else {
                c->squares[y][x].feat = FEAT_PERM;
            }
        }
    }
    if (mode == 1) sqinfo_on(c->squares[3][3].info, SQUARE_FEEL);
    place_feeling(c);
    next = randint0(100000);
    printf("F\t%u\t%d\t%d\t%d\t%u\t", seed, mode, count, c->feeling_squares, next);
    for (y = 0; y < c->height; ++y) {
        for (x = 0; x < c->width; ++x) {
            putchar(square_isfeel(c, loc(x, y)) ? '1' : '0');
        }
    }
    putchar('\n');
    cave_free(c);
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 4 };
    static struct feature features[FEAT_MAX];
    static const unsigned int seeds[] = { 0, 1, 2, 3, 4, 17, 47, 12345 };
    static const int depths[] = { 0, 12, 13, 14, 15, 20, 22, 101, 105, 15015 };
    size_t i, j;

    z_info = &constants;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_PASSABLE);
    flag_on(features[FEAT_LAVA].flags, TF_SIZE, TF_PASSABLE);
    flag_on(features[FEAT_LAVA].flags, TF_SIZE, TF_FIERY);
    Rand_quick = true;
    for (i = 0; i < N_ELEMENTS(seeds); ++i) {
        for (j = 0; j < N_ELEMENTS(depths); ++j) labyrinth(seeds[i], depths[j]);
    }
    feeling(3, 3, 0);
    feeling(7, 1, 5);
    feeling(17, 1, 12);
    feeling(23, 0, 2);
    feeling(37, 2, 4);
    feeling(139, 3, 18);
    return 0;
}
