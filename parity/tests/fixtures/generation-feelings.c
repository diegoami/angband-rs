#include "angband.h"
#include "cave.h"
#include "player.h"

/* Pinned generate.c feeling routines. */

static void capture(int depth, uint32_t rating, bool good_item, bool lose_arts)
{
    struct chunk chunk = { .depth = depth, .obj_rating = rating, .mon_rating = rating, .good_item = good_item };
    struct player p = {0};
    p.opts.opt[OPT_birth_lose_arts] = lose_arts;
    int object = calc_obj_feeling(&chunk, &p);
    int monster = calc_mon_feeling(&chunk);
    printf("%d\t%u\t%d\t%d\t%d\t%d\t%d\n", depth, (unsigned)rating, good_item, lose_arts, object, monster, object + monster);
}

int main(void)
{
    const int depths[] = { -1, 0, 1, 13, 99 };
    const uint32_t boundaries[] = { 10, 40, 50, 150, 160, 400, 640, 800, 1500, 2500, 4500, 7000, 10000, 40000, 160000, 160001 };
    puts("depth\trating\tartifact\tlose_arts\tobjects\tmonsters\tcombined");
    for (size_t d = 0; d < N_ELEMENTS(depths); ++d) {
        int depth = depths[d];
        uint32_t scale = depth > 0 ? depth : 1;
        for (int good_item = 0; good_item <= 1; ++good_item) {
            for (int lose_arts = 0; lose_arts <= 1; ++lose_arts) {
                capture(depth, 0, good_item, lose_arts);
                for (size_t b = 0; b < N_ELEMENTS(boundaries); ++b) {
                    capture(depth, boundaries[b] * scale - 1, good_item, lose_arts);
                    capture(depth, boundaries[b] * scale, good_item, lose_arts);
                    capture(depth, (boundaries[b] + 1) * scale, good_item, lose_arts);
                }
                capture(depth, UINT32_MAX - 1, good_item, lose_arts);
                capture(depth, UINT32_MAX, good_item, lose_arts);
            }
        }
    }
    return 0;
}
