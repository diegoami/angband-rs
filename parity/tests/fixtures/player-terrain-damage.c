/* Exercise the normal damage query with synthetic terrain and carried gear. */
#include "angband.h"
#include "cave.h"
#include "obj-gear.h"
#include "init.h"
#include "player-util.h"
#include "project.h"
#include "z-rand.h"

static void run(int fiery, int resistance, int feather, int actual)
{
    struct object_kind kind = { .tval = TV_BOOTS, .sval = 1, .name = "& Test boot~" };
    struct object known = { .kind = &kind, .number = 1 };
    struct object boots = { .kind = &kind, .known = &known, .tval = TV_BOOTS, .sval = 1,
        .number = 1, .to_h = 2 };
    struct equip_slot slot = { .type = EQUIP_BOOTS, .name = "feet", .obj = &boots };
    struct object learned = { 0 };
    struct player_race race = { 0 };
    struct player_upkeep upkeep = { 0 };
    struct player actor = { .race = &race, .body = { .count = 1, .slots = &slot },
        .gear = &boots, .gear_k = &known, .obj_k = &learned, .upkeep = &upkeep };
    struct square row[] = { { .feat = fiery } };
    struct square *rows[] = { row };
    struct chunk level = { .height = 1, .width = 1, .squares = rows };
    player = &actor;
    cave = &level;
    actor.state.el_info[ELEM_FIRE].res_level = resistance;
    if (feather) of_on(actor.state.flags, OF_FEATHER);
    state_i = 0;
    Rand_state_init(117);
    Rand_quick = false;

    int damage = player_check_terrain_damage(&actor, loc(0, 0), actual);
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", fiery, resistance, feather, actual,
        damage, randint0(100000), known.el_info[ELEM_FIRE].res_level,
        of_has(known.flags, OF_FEATHER));
    cave = NULL;
    player = NULL;
}

int main(void)
{
    struct angband_constants constants = { 0 };
    struct feature terrain[2] = { { 0 }, { 0 } };
    struct projection effects[PROJ_FIRE + 1] = { 0 };
    z_info = &constants;
    f_info = terrain;
    projections = effects;
    flag_on(terrain[1].flags, TF_SIZE, TF_FIERY);
    projections[PROJ_FIRE].numerator = 2;
    projections[PROJ_FIRE].denominator = (random_value) { .base = 4, .dice = 1, .sides = 3 };
    puts("fiery\tresistance\tfeather\tactual\tdamage\tnext_draw\tknown_element\tknown_feather");
    for (int fiery = 0; fiery <= 1; ++fiery)
        for (int resistance = -1; resistance <= 3; ++resistance)
            for (int feather = 0; feather <= 1; ++feather)
                for (int actual = 0; actual <= 1; ++actual)
                    run(fiery, resistance, feather, actual);
    return 0;
}
