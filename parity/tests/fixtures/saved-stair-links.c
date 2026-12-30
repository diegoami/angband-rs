#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"

/* PINNED_PERSISTENT_STAIRS */

static void output_links(char category, struct connector *link)
{
    printf("%c", category);
    for (; link; link = link->next) {
        printf("\t%d,%d,%d,%d", link->grid.x, link->grid.y, link->feat,
            link->info && sqinfo_has(link->info, SQUARE_GLOW));
    }
    putchar('\n');
}

static void capture(int mask)
{
    char *names[] = { "far above", "above", "below", "far below" };
    int depths[] = { 18, 19, 21, 22 };
    struct level levels[4] = { {0} };
    struct chunk chunks[4] = { {0} };
    struct chunk *saved[4];
    struct connector incoming[4][3] = {0};
    bitflag flags[4][SQUARE_SIZE] = {0};
    struct connector existing = { .grid = { .x = 1, .y = 1 }, .feat = FEAT_LESS };
    struct dun_data generation = { .join = &existing };
    int index;

    world = NULL;
    chunk_list = saved;
    chunk_list_max = 0;
    for (index = 0; index < 4; ++index) {
        int outward = (index < 2) ? FEAT_MORE : FEAT_LESS;
        int inward = (index < 2) ? FEAT_LESS : FEAT_MORE;
        levels[index].depth = depths[index];
        levels[index].name = names[index];
        if (index != 2 || !(mask & 32)) {
            levels[index].next = world;
            world = &levels[index];
        }
        chunks[index].name = names[index];
        if (index != 1 || !(mask & 16)) chunks[index].join = &incoming[index][0];
        if (mask & (1 << index)) saved[chunk_list_max++] = &chunks[index];
        incoming[index][0].grid = loc(2 + index, 9);
        incoming[index][0].feat = outward;
        incoming[index][0].next = &incoming[index][1];
        incoming[index][1].grid = loc(11, 12);
        incoming[index][1].feat = inward;
        incoming[index][1].next = &incoming[index][2];
        incoming[index][2].grid = loc(8 + index, 3);
        incoming[index][2].feat = outward;
        incoming[index][2].info = flags[index];
        sqinfo_on(incoming[index][2].info, SQUARE_GLOW);
    }

    printf("C\t%d\n", mask);
    get_join_info(&(struct player) { .depth = 20 }, &generation);
    output_links('J', generation.join);
    output_links('A', generation.one_off_above);
    output_links('B', generation.one_off_below);
    for (index = 0; index < 4; ++index) {
        int dir;
        for (dir = 0; dir < 2; ++dir) {
            int height = 7, width = 8;
            get_min_level_size(&chunks[index], &height, &width, dir);
            printf("D\t%d\t%d\t%d\t%d\n", index, dir, height, width);
        }
    }
    if (generation.join != &existing) {
        struct connector *tail = generation.join;
        while (tail->next != &existing) tail = tail->next;
        tail->next = NULL;
        cave_connectors_free(generation.join);
    }
    cave_connectors_free(generation.one_off_above);
    cave_connectors_free(generation.one_off_below);
    chunk_list = NULL;
    chunk_list_max = 0;
    world = NULL;
}

int main(void)
{
    const int masks[] = { 0, 15, 9, 3, 5, 23, 45 };
    size_t i;
    for (i = 0; i < N_ELEMENTS(masks); ++i) capture(masks[i]);
    return 0;
}
