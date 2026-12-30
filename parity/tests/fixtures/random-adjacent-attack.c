#include "angband.h"
#include "cave.h"
#include "init.h"
#include "mon-predicate.h"
#include "monster.h"
#include "player-timed.h"
#include "z-rand.h"

static struct loc selected;
static int attack_count;
static int energy_at_attack;
static uint16_t messages_at_attack;

static void record_melee(struct player *p, struct loc grid)
{
    selected = grid;
    ++attack_count;
    energy_at_attack = p->upkeep->energy_use;
    messages_at_attack = messages_num();
}

/* PINNED_ADJACENT_ATTACK */

static void probe(unsigned seed, int mode, int confused)
{
    static struct monster_race race;
    int16_t timed[TMD_MAX] = { 0 };
    struct player_upkeep upkeep = { .energy_use = 37 };
    struct player p = {
        .grid = { .x = mode == 5 ? 0 : 2, .y = mode == 5 ? 0 : 2 },
        .timed = timed,
        .upkeep = &upkeep,
    };
    int i, slot = 1;
    bool result;
    unsigned next;

    cave = cave_new(5, 5);
    messages_init();
    timed[TMD_CONFUSED] = confused;
    selected = loc(-1, -1);
    attack_count = 0;
    energy_at_attack = -1;
    messages_at_attack = 0;
    for (i = 0; i < 8; ++i) {
        struct loc grid = loc_sum(p.grid, ddgrid_ddd[i]);
        if (!square_in_bounds(cave, grid) || mode == 0 || (mode == 1 && i != 4)) continue;
        square_set_mon(cave, grid, slot);
        if (mode != 4 || i == 6) cave->monsters[slot].race = &race;
        if (mode == 3 || (mode == 2 && i % 2 == 0))
            mflag_on(cave->monsters[slot].mflag, MFLAG_CAMOUFLAGE);
        ++slot;
    }
    Rand_value = seed;
    result = probe_random_adjacent_attack(&p);
    next = randint0(100000);
    printf("%u\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%d\t%u\t%s\t%u\n",
        seed, mode, confused, result, attack_count, selected.x, selected.y,
        energy_at_attack, messages_at_attack, upkeep.energy_use, messages_num(),
        messages_num() ? message_str(0) : "-", next);
    messages_free();
    cave_free(cave);
    cave = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 12, .move_energy = 83 };
    static const unsigned seeds[] = { 0, 1, 2, 3, 4, 5, 6, 7, 17, 47, 123, 12345 };
    size_t i;
    int mode, confused;

    z_info = &constants;
    Rand_quick = true;
    for (i = 0; i < N_ELEMENTS(seeds); ++i)
        for (mode = 0; mode < 6; ++mode)
            for (confused = 0; confused < 2; ++confused)
                probe(seeds[i], mode, confused);
    return 0;
}
