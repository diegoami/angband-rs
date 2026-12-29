#include "angband.h"
#include "cave.h"
#include "game-input.h"
#include "init.h"
#include "mon-util.h"
#include "player.h"
#include "player-birth.h"
#include "player-timed.h"
#include "target.h"

static bool panel_contains_target;
static bool in_panel(unsigned int y, unsigned int x)
{
    return panel_contains_target;
}

static void record(const char *scenario, int operation)
{
    const bool okay = target_okay();
    const bool sighted = target_sighted();
    struct loc target_grid = loc(0, 0);
    target_get(&target_grid);
    const struct monster *const selected = target_get_monster();
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", scenario, operation,
        target_is_set(), okay, sighted, target_grid.x, target_grid.y,
        selected ? selected->midx : 0);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    cave = cave_new(11, 9);
    for (int y = 0; y < cave->height; ++y) {
        for (int x = 0; x < cave->width; ++x) square_set_feat(cave, loc(x, y), FEAT_FLOOR);
    }
    player->grid = loc(3, 3);
    const struct loc origin = loc(6, 3);
    const struct loc moved = loc(7, 4);
    struct monster *monster = cave_monster(cave, 1);
    monster->midx = 1;
    monster->race = &r_info[1];
    monster->grid = origin;
    mflag_on(monster->mflag, MFLAG_VISIBLE);
    mflag_on(monster->mflag, MFLAG_VIEW);
    panel_contains_hook = in_panel;
    panel_contains_target = true;

    puts("scenario\toperation\tset\tokay\tsighted\tx\ty\tmonster");
    record("initial", 0);
    record("visible", target_set_monster(monster));
    monster->grid = moved;
    record("moved", 0);
    panel_contains_target = false;
    record("outside_panel", 0);
    panel_contains_target = true;
    mflag_off(monster->mflag, MFLAG_VISIBLE);
    record("lost_visibility", 0);
    mflag_on(monster->mflag, MFLAG_VISIBLE);
    mflag_on(monster->mflag, MFLAG_CAMOUFLAGE);
    record("camouflage", target_set_monster(monster));
    mflag_off(monster->mflag, MFLAG_CAMOUFLAGE);
    player->timed[TMD_IMAGE] = 1;
    record("hallucinating", target_set_monster(monster));
    player->timed[TMD_IMAGE] = 0;
    monster->grid = origin;
    square_set_feat(cave, loc(5, 3), FEAT_GRANITE);
    record("wall", target_set_monster(monster));
    square_set_feat(cave, loc(5, 3), FEAT_FLOOR);
    record("visible_again", target_set_monster(monster));
    target_fix();
    record("fixed_clear", target_set_monster(NULL));
    mflag_off(monster->mflag, MFLAG_VIEW);
    target_release();
    record("released_lost_view", 0);
    target_set_location(2, 4);
    record("point_unseen", 0);
    sqinfo_on(square(cave, loc(4, 2))->info, SQUARE_SEEN);
    record("point_seen", 0);
    panel_contains_target = false;
    record("point_outside_panel", 0);
    target_set_location(0, 0);
    record("point_edge", 0);
    target_set_location(2, 4);
    record("clear_point", target_set_monster(NULL));

    cave_free(cave);
    cave = NULL;
    cleanup_angband();
    return 0;
}
