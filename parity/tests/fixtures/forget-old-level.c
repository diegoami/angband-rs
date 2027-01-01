#include "angband.h"
#include "cave.h"
#include "init.h"
#include "mon-make.h"
#include "obj-knowledge.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "object.h"
#include "player-history.h"
#include "player.h"

/* PINNED_FORGET_LEVEL */

static struct object *artifact_at(struct chunk *chunk, struct artifact *artifact, struct loc grid)
{
    struct object *obj = object_new();
    obj->grid = grid;
    obj->artifact = artifact;
    obj->number = 1;
    list_object(chunk, obj);
    pile_insert_end(&chunk->squares[grid.y][grid.x].obj, obj);
    return obj;
}

static void run(int scenario, bool remember, bool lose)
{
    struct player_upkeep upkeep = {0};
    struct player p = { .upkeep = &upkeep };
    struct artifact artifacts[3] = { {0}, { .aidx = 1 }, { .aidx = 2 } };
    struct artifact_upkeep created[3] = { {0}, { .aidx = 1, .created = true },
        { .aidx = 2, .created = true } };
    struct object *known_in_source;
    struct loc grid = loc(1, 2);
    bitflag flags[HIST_SIZE];

    player = &p;
    a_info = artifacts;
    aup_info = created;
    if (lose) p.opts.opt[OPT_birth_lose_arts] = true;
    cave = cave_new(4, 4);
    known_in_source = artifact_at(cave, &artifacts[1], grid);
    artifact_at(cave, &artifacts[2], grid);
    if (remember) {
        p.cave = cave_new(4, 4);
        known_in_source->known = artifact_at(p.cave, &artifacts[1], grid);
    }
    p.upkeep->object = known_in_source;
    hist_wipe(flags);
    hist_on(flags, HIST_ARTIFACT_KNOWN);
    history_add_full(&p, flags, 1, 1, 1, 3, "known artifact");
    hist_wipe(flags);
    hist_on(flags, HIST_ARTIFACT_UNKNOWN);
    history_add_full(&p, flags, 2, 1, 1, 4, "unidentified artifact");

    forget_cave(&p);
    printf("C\t%d\t%d\t%d\t%d\t%zu\n", scenario,
        cave != NULL, p.cave != NULL, p.upkeep->object != NULL, p.hist.next);
    for (int i = 1; i < 3; ++i) {
        printf("A\t%d\t%d\t%d\n", i, created[i].created,
            hist_has(p.hist.entries[i - 1].type, HIST_ARTIFACT_LOST) != 0);
    }
    history_clear(&p);
    player = NULL;
    a_info = NULL;
    aup_info = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 4, .a_max = 3 };
    z_info = &constants;
    run(0, true, false);
    run(1, true, true);
    run(2, false, false);
    run(3, false, true);
    return 0;
}
