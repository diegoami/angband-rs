#include "angband.h"
#include "init.h"
#include "monster.h"
#include "obj-curse.h"
#include "obj-slays.h"
#include "obj-util.h"
#include "object.h"
#include "player.h"

/* PINNED_STANDARD_DAMAGE */

int main(void)
{
    struct angband_constants constants = { .curse_max = 2 };
    struct brand local_brands[2] = { {0}, { .vuln_flag = RF_HURT_FIRE, .multiplier = 3 } };
    struct slay local_slays[2] = { {0}, { .multiplier = 5 } };
    struct object curse_template = { .to_d = -4, .weight = 15 };
    struct curse local_curses[2] = { {0}, { .obj = &curse_template } };
    struct curse_data curse_data[2] = { {0}, { .power = 1 } };
    z_info = &constants;
    brands = local_brands;
    slays = local_slays;
    curses = local_curses;

    puts("mode\tseed\tmelee\tranged\tnext_rng");
    for (int mode = 0; mode < 8; ++mode) {
        struct player p = {0};
        struct monster_race race = {0};
        struct monster mon = { .race = &race };
        struct object weapon = { .dd = 3, .ds = 5, .to_d = 6 - mode };
        struct object missile = { .dd = 2, .ds = 6, .to_d = mode - 5, .weight = 12 * mode - 9 };
        struct object launcher = { .to_d = -2 + mode };
        p.state.ammo_mult = 2 + mode % 4;
        if (mode & 1) rf_on(race.flags, RF_HURT_FIRE);
        if (mode & 2) of_on(missile.flags, OF_THROWING);
        if (mode & 4) {
            weapon.curses = curse_data;
            missile.curses = curse_data;
            launcher.curses = curse_data;
        }
        for (int seed = 0; seed < 8; ++seed) {
            struct object *held = seed % 4 == 0 ? NULL : &weapon;
            struct object *bow = seed % 3 == 0 ? &launcher : NULL;
            int brand = seed & 1;
            int slay = (seed >> 1) & 1;
            state_i = 0;
            Rand_state_init(90210U + 17 * mode + seed);
            Rand_quick = false;
            int melee = melee_damage(&mon, held, brand, slay);
            int ranged = ranged_damage(&p, &mon, &missile, bow, brand, slay);
            printf("%d\t%d\t%d\t%d\t%d\n", mode, seed, melee, ranged, randint0(100000));
        }
    }
    return 0;
}
