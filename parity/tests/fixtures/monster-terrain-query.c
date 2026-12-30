#include "angband.h"
#include "cave.h"
#include "mon-util.h"
#include "monster.h"

int main(void)
{
    struct feature terrain[3] = { { .resist_flag = RF_IM_FIRE },
        { .resist_flag = RF_IM_FIRE }, { .resist_flag = RF_IM_COLD } };
    flag_on(terrain[1].flags, TF_SIZE, TF_FIERY);
    flag_on(terrain[2].flags, TF_SIZE, TF_FIERY);
    f_info = terrain;
    struct square row[1] = { 0 };
    struct square *grids[] = { row };
    struct chunk cave = { .width = 1, .height = 1, .squares = grids };
    puts("feature\tresistance\tdamage");
    for (int feature = 0; feature < 3; ++feature) {
        row[0].feat = (uint8_t)feature;
        for (unsigned flags = 0; flags < 4; ++flags) {
            struct monster_race live = { 0 };
            struct monster_race original = { 0 };
            if (flags & 1u) rf_on(live.flags, RF_IM_FIRE);
            else rf_on(original.flags, RF_IM_FIRE);
            if (flags & 2u) rf_on(live.flags, RF_IM_COLD);
            else rf_on(original.flags, RF_IM_COLD);
            struct monster monster = { .race = &live, .original_race = &original, .grid = { 0, 0 } };
            printf("%d\t%u\t%d\n", feature, flags, monster_taking_terrain_damage(&cave, &monster));
        }
    }
    return 0;
}
