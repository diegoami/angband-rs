#include "angband.h"
#include "init.h"
#include "player.h"
#include "player-quest.h"
#include "player-util.h"

static void capture(int depth, int added, int visited, int first, int second, int recall, bool forced)
{
    struct quest quests[] = { { .level = first }, { .level = second } };
    struct player p = { .max_depth = visited, .recall_depth = recall, .quests = quests };
    p.opts.opt[OPT_birth_force_descend] = forced;
    int destination = dungeon_get_next_level(&p, depth, added);
    player_set_recall_depth(&p);
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", z_info->max_depth, z_info->stair_skip,
        depth, added, visited, first, second, recall, forced, destination, p.recall_depth);
}

int main(void)
{
    const int maximums[] = { 1, 16, 128 };
    const int skips[] = { 1, 3, 7 };
    struct angband_constants constants = { .quest_max = 2 };
    z_info = &constants;
    puts("max_depth\tskip\tdepth\tadded\tvisited\tquest_first\tquest_second\trecall\tforced\tdestination\trecall_result");
    for (size_t d = 0; d < N_ELEMENTS(maximums); ++d) {
        for (size_t s = 0; s < N_ELEMENTS(skips); ++s) {
            int last = maximums[d] - 1;
            constants.max_depth = maximums[d];
            constants.stair_skip = skips[s];
            capture(0, 1, 0, 0, 0, 0, false);
            capture(0, 1, 0, 0, 0, -6, true);
            capture(2, 1, 2, 255, 3, 2, true);
            capture(4, 2, 4, 7, 5, 0, true);
            capture(8, -1, 8, 7, 8, 2, true);
            capture(1, -3, 1, 255, 255, 0, false);
            capture(2, 0, 9, 2, 255, 0, true);
            capture(4, 0, 4, 255, 255, 8, true);
            capture(last, 5, last, 255, 255, 6, true);
            capture(last, -1, last, 255, 255, 0, false);
            capture(510, 100, last, 255, 255, 0, true);
            capture(-3, 0, 0, 0, 0, -1, false);
        }
    }
    return 0;
}
