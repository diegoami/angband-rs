#include "angband.h"
#include "cave.h"
#include "effect-handler.h"
#include "monster.h"
#include "source.h"
#include "z-rand.h"
#include <inttypes.h>
#include <stddef.h>

static void observe(const char *scenario, struct source origin, int target)
{
    struct monster monsters[5] = { {0} };
    struct monster_race live_race = {0};
    struct chunk level = {0};
    effect_handler_context_t invocation = { .origin = origin };
    struct monster *selected;
    int i, next;
    uint32_t rng;

    for (i = 1; i < 5; ++i) {
        if (i != 3) {
            monsters[i].midx = i;
            monsters[i].race = &live_race;
        }
    }
    monsters[1].target.midx = target;
    level.monsters = monsters;
    level.mon_max = 5;
    cave = &level;
    Rand_quick = true;
    Rand_value = 386719;
    selected = monster_target_monster(&invocation);
    rng = Rand_value;
    next = randint0(100000);
    printf("%s\t%d\t%d\t%d\t%td\t%d\t%" PRIu32 "\t%d\n", scenario,
        origin.what, origin.what == SRC_MONSTER ? origin.which.monster : 0,
        target, selected ? selected - monsters : 0,
        selected && selected->race, rng, next);
    cave = NULL;
}

int main(void)
{
    puts("case\torigin\tsource\ttarget\tselected_slot\tlive\trng\tnext");
    observe("none", source_none(), 2);
    observe("player", source_player(), 2);
    observe("trap", source_trap(NULL), 2);
    observe("object", source_object(NULL), 2);
    observe("chest", source_chest_trap(NULL), 2);
    observe("zero-source", source_monster(0), 2);
    observe("negative-source", source_monster(-1), 2);
    observe("no-target", source_monster(1), 0);
    observe("negative-target", source_monster(1), -1);
    observe("live-target", source_monster(1), 2);
    observe("dead-slot", source_monster(1), 3);
    observe("last-slot", source_monster(1), 4);
    observe("self-target", source_monster(1), 1);
    return 0;
}
