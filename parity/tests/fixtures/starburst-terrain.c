#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"

struct starburst_case {
    uint32_t seed;
    bool quick;
    int width, height, y1, x1, y2, x2;
    int feature, light, special, smooth, baseline;
};

static void print_run(const struct square *sq, int count)
{
    printf("%d:%u:", count, sq->feat);
    for (size_t i = 0; i < SQUARE_SIZE; ++i) printf("%02x", (unsigned)sq->info[i]);
}

static void capture(const struct starburst_case *test)
{
    struct chunk *c = cave_new(test->height, test->width);
    int middle_x = test->width / 2, middle_y = test->height / 2;
    struct object item = { 0 };
    struct monster_race occupant = { 0 };
    for (int y = 0; y < c->height; ++y) {
        for (int x = 0; x < c->width; ++x) {
            struct loc grid = loc(x, y);
            bool edge = !x || !y || x == c->width - 1 || y == c->height - 1;
            int feat = edge ? FEAT_PERM : test->baseline;
            if (!edge && (x + 2 * y) % 17 == 0) feat = FEAT_GRANITE;
            square_set_feat(c, grid, feat);
            if ((x + y) % 7 == 0) sqinfo_on(square(c, grid)->info, SQUARE_GLOW);
        }
    }

    sqinfo_on(square(c, loc(middle_x, middle_y))->info, SQUARE_VAULT);
    c->squares[middle_y][middle_x + 1].obj = &item;
    c->squares[middle_y][middle_x - 1].mon = 1;
    cave_monster(c, 1)->race = &occupant;
    if (test->smooth) flag_on(f_info[test->feature].flags, TF_SIZE, TF_SMOOTH);

    Rand_quick = test->quick;
    if (test->quick) Rand_value = test->seed;
    else Rand_state_init(test->seed);
    bool result = generate_starburst_room(c, test->y1, test->x1, test->y2,
        test->x2, test->light, test->feature, test->special);
    int next = randint0(100000);

    printf("%u\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t",
        test->seed, test->quick, test->width, test->height, test->y1, test->x1,
        test->y2, test->x2, test->feature, test->light, test->special,
        test->smooth, test->baseline, result, next);
    const struct square *previous = square(c, loc(0, 0));
    int count = 0;
    for (int y = 0; y < c->height; ++y) {
        for (int x = 0; x < c->width; ++x) {
            const struct square *sq = square(c, loc(x, y));
            if (sq->feat != previous->feat || memcmp(sq->info, previous->info, SQUARE_SIZE)) {
                print_run(previous, count);
                putchar(',');
                previous = sq;
                count = 0;
            }
            ++count;
        }
    }
    print_run(previous, count);
    putchar('\n');

    if (test->smooth) flag_off(f_info[test->feature].flags, TF_SIZE, TF_SMOOTH);
    c->squares[middle_y][middle_x + 1].obj = NULL;
    c->squares[middle_y][middle_x - 1].mon = 0;
    cave_monster(c, 1)->race = NULL;
    cave_free(c);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    const struct starburst_case tests[] = {
        { 1, false, 23, 19, 1, 1, 17, 21, FEAT_FLOOR, 0, 0, 0, FEAT_GRANITE },
        { 17, false, 23, 19, 1, 1, 17, 21, FEAT_FLOOR, 1, 1, 0, FEAT_GRANITE },
        { 0, true, 23, 19, 1, 1, 17, 21, FEAT_FLOOR, 1, 1, 0, FEAT_GRANITE },
        { 101, false, 66, 22, 1, 1, 20, 64, FEAT_FLOOR, 1, 0, 0, FEAT_GRANITE },
        { 2026, false, 66, 22, 2, 1, 19, 64, FEAT_LAVA, 0, 0, 0, FEAT_FLOOR },
        { 65535, false, 22, 66, 1, 2, 64, 19, FEAT_LAVA, 0, 0, 0, FEAT_FLOOR },
        { 17, false, 52, 48, 1, 1, 46, 50, FEAT_LAVA, 0, 0, 0, FEAT_FLOOR },
        { 101, false, 49, 49, 1, 1, 47, 47, FEAT_GRANITE, 0, 0, 1, FEAT_FLOOR },
        { 17, false, 21, 21, 2, 2, 18, 18, FEAT_PASS_RUBBLE, 1, 0, 1, FEAT_FLOOR },
        { 17, false, 21, 21, 2, 2, 18, 18, FEAT_PASS_RUBBLE, 1, 0, 0, FEAT_FLOOR },
        { 5, false, 19, 17, -1, 1, 15, 17, FEAT_FLOOR, 1, 0, 0, FEAT_GRANITE },
        { 5, false, 19, 17, 1, 3, 15, 5, FEAT_FLOOR, 1, 0, 0, FEAT_GRANITE },
        { 3, false, 7, 7, 0, 0, 6, 6, FEAT_GRANITE, 1, 0, 0, FEAT_FLOOR },
        { 5, false, 12, 45, 1, 1, 43, 10, FEAT_FLOOR, 0, 1, 0, FEAT_GRANITE },
    };
    puts("seed\tquick\twidth\theight\ty1\tx1\ty2\tx2\tfeature\tlight\tspecial\tsmooth\tbaseline\tresult\tnext_rng\truns");
    for (size_t i = 0; i < N_ELEMENTS(tests); ++i) capture(&tests[i]);
    cleanup_angband();
    return 0;
}
