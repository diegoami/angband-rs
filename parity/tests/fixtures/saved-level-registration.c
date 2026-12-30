#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"

/* PINNED_SAVED_LEVEL_REGISTRATION */

static void output(const char *tag, struct chunk *c)
{
    int x, y;

    printf("%s\t%s\t%d\t%d\t%d\t%d\t%d\t%u\n", tag, c->name,
        c->height, c->width, c->depth, c->turn, c->mon_cnt, c->obj_rating);
    for (y = 0; y < c->height; ++y) {
        for (x = 0; x < c->width; ++x) {
            const struct square *sq = square(c, loc(x, y));
            printf("S\t%d\t%d\t%d\t%d\t%d\n", x, y, sq->feat, sq->mon,
                sqinfo_has(sq->info, SQUARE_GLOW) != 0);
        }
    }
}

static void capture(int known, int keep_all)
{
    struct chunk *first, *source, *saved;
    int x, y;
    char *key = known ? "lower hall known" : "lower hall";

    turn = 100;
    first = cave_new(1, 1);
    first->name = string_make("staging");
    chunk_list_add(first);
    source = cave_new(3, 4);
    source->name = string_make("old name");
    source->depth = 8;
    source->mon_cnt = 1;
    source->obj_rating = 900;
    for (y = 0; y < source->height; ++y) {
        for (x = 0; x < source->width; ++x) {
            struct square *sq = &source->squares[y][x];
            sq->feat = (x + y) % 2 ? FEAT_FLOOR : FEAT_PERM;
            if (x == y) sqinfo_on(sq->info, SQUARE_GLOW);
        }
    }
    source->squares[1][2].mon = 3;
    turn = 682;
    cave_store(source, known, keep_all);
    saved = chunk_find_name(key);
    printf("C\t%d\t%d\t%d\t%d\t%d\t%d\n", known, keep_all, chunk_list_max,
        saved == source, chunk_list[0] == first, chunk_list[1] == saved);
    output("stored", saved);
    output("source", source);
    if (source != saved) cave_free(saved);
    cave_free(source);
    cave_free(first);
    mem_free(chunk_list);
    chunk_list = NULL;
    chunk_list_max = 0;
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 8 };
    static struct level level = { .name = "lower hall", .depth = 8 };
    z_info = &constants;
    world = &level;
    capture(0, 0);
    capture(0, 1);
    capture(1, 0);
    capture(1, 1);
    return 0;
}
