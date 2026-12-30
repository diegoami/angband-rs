#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "init.h"
#include "monster.h"
#include "object.h"
#include "player-timed.h"
#include "player.h"
#include "target.h"
#include "z-rand.h"
#include <inttypes.h>

#define SIDE 5

struct base_case {
    const char *scenario, *name;
    bool weapon, current, reference, targeted;
};

static void run(const struct base_case *test)
{
    struct player owner = { .lev = 27, .depth = 6, .chp = 31 };
    int16_t timed[TMD_MAX] = {0};
    struct object weapon = { .dd = 2, .ds = 5, .to_d = 3 };
    struct equip_slot slot = { .name = "weapon", .obj = test->weapon ? &weapon : NULL };
    struct monster_race live_race = { .spell_power = 37 }, reference_race = { .spell_power = 89 };
    struct monster monsters[2] = { {0} };
    struct feature terrain[1] = { {0} };
    struct square cells[SIDE][SIDE] = { { {0} } };
    bitflag info[SIDE][SIDE][SQUARE_SIZE] = { { {0} } };
    struct square *rows[SIDE];
    struct chunk level = { .depth = 18, .width = SIDE, .height = SIDE, .mon_max = 2 };
    struct angband_constants constants = { .max_sight = 19, .max_range = 10 };
    expression_base_value_f query;
    int x, y, value, next;
    uint32_t rng;

    for (y = 0; y < SIDE; ++y) {
        rows[y] = cells[y];
        for (x = 0; x < SIDE; ++x) cells[y][x].info = info[y][x];
    }
    flag_on(terrain[0].flags, TF_SIZE, TF_PROJECT);
    flag_on(terrain[0].flags, TF_SIZE, TF_PASSABLE);
    f_info = terrain;
    level.squares = rows;
    level.monsters = monsters;
    level.mon_current = test->current ? 1 : 0;
    monsters[1].race = &live_race;
    monsters[1].midx = 1;
    monsters[1].grid = loc(2, 1);
    monsters[1].hp = 13;
    monsters[1].maxhp = 31;
    mflag_on(monsters[1].mflag, MFLAG_VISIBLE);
    cells[1][2].mon = 1;
    owner.timed = timed;
    owner.body.count = 1;
    owner.body.slots = &slot;
    owner.grid = loc(1, 1);
    player = &owner;
    cave = &level;
    z_info = &constants;
    ref_race = test->reference ? &reference_race : NULL;
    target_set_monster(NULL);
    if (test->targeted && !target_set_monster(&monsters[1])) exit(2);
    Rand_quick = true;
    Rand_value = 386719;
    query = effect_value_base_by_name(test->name);
    value = query ? query() : -999;
    rng = Rand_value;
    next = randint0(100000);
    printf("%s\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%d\n",
        test->scenario, test->name, test->weapon, test->current, test->reference,
        test->targeted, query != NULL, value, rng, next);
    target_set_monster(NULL);
    ref_race = NULL;
    cave = NULL;
    player = NULL;
    f_info = NULL;
    z_info = NULL;
}

int main(void)
{
    const struct base_case cases[] = {
        { "level", "player_level", false, false, false, false },
        { "depth", "DUNGEON_LEVEL", false, false, false, false },
        { "sight", "MAX_SIGHT", false, false, false, false },
        { "hp", "PLAYER_HP", false, false, false, false },
        { "unknown", "PLAYER_DAMAGE", false, false, false, false },
        { "empty-weapon", "WEAPON_DAMAGE", false, false, false, false },
        { "weapon", "WEAPON_DAMAGE", true, false, false, false },
        { "no-spell-race", "SPELL_POWER", false, false, false, false },
        { "current-race", "SPELL_POWER", false, true, false, false },
        { "reference-race", "SPELL_POWER", false, false, true, false },
        { "reference-wins", "SPELL_POWER", false, true, true, false },
        { "no-target", "MONSTER_PERCENT_HP_GONE", false, false, false, false },
        { "target", "MONSTER_PERCENT_HP_GONE", false, false, false, true },
    };
    puts("case\tname\tweapon\tcurrent\treference\ttargeted\tfound\tvalue\trng\tnext");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) run(&cases[i]);
    return 0;
}
