#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "mon-spell.h"
#include "monster.h"
#include "player.h"

static void emit_flags(const bitflag *flags, size_t count)
{
    for (size_t i = 0; i < count; ++i) printf("%02x", (unsigned)flags[i]);
}

static void run_case(int current, int tracking, bool known)
{
    struct angband_constants constants = { .r_max = 2, .mon_blows_max = 2 };
    struct monster_blow blows[2][2] = { 0 };
    struct monster_race catalog[2] = { 0 };
    struct monster_blow observed[2][2] = { 0 };
    bool known_blows[2][2] = { 0 };
    struct monster_lore lore[2] = { 0 };
    z_info = &constants;
    l_list = lore;
    for (int i = 0; i < 2; ++i) {
        catalog[i].ridx = i;
        catalog[i].blow = blows[i];
        blows[i][0].dice.base = 3 + i;
        blows[i][1].dice.base = 5 + i;
        observed[i][0].times_seen = 2 + i;
        lore[i].blows = observed[i];
        lore[i].blow_known = known_blows[i];
        lore[i].sights = (uint16_t)(10 + i);
    }
    rsf_on(catalog[0].spell_flags, RSF_HEAL);
    rsf_on(catalog[1].spell_flags, RSF_BLINK);
    struct monster monster = { .race = &catalog[current], .original_race = &catalog[1 - current] };
    struct player_upkeep upkeep = { .redraw = 0x80 };
    if (tracking == 1) upkeep.monster_race = &catalog[current];
    if (tracking == 2) upkeep.monster_race = &catalog[1 - current];
    struct player participant = { .upkeep = &upkeep };
    struct monster_lore *selected = &lore[current];
    selected->all_known = known;
    lore_do_probe(tracking == 3 ? NULL : &participant, &monster);
    printf("%d\t%d\t%d\t%u\t%u\t%u\t%d\t%d\t", current, tracking, known, upkeep.redraw,
        selected->sights, lore[1 - current].sights, selected->all_known, lore[1 - current].all_known);
    printf("%d%d%d%d%d\t%d%d\t%d\t%d\t%u\t", selected->armour_known, selected->drop_known,
        selected->sleep_known, selected->innate_freq_known, selected->spell_freq_known,
        selected->blow_known[0], selected->blow_known[1], selected->blows[0].dice.base,
        selected->blows[1].dice.base, selected->blows[0].times_seen);
    emit_flags(selected->flags, RF_SIZE);
    putchar('\t');
    emit_flags(selected->spell_flags, RSF_SIZE);
    putchar('\n');
}

int main(void)
{
    puts("race\ttracking\tknown\tredraw\tsights\tother_sights\tall_known\tother_known\tproperties\tblows_known\tdice0\tdice1\tseen\tflags\tspells");
    for (int race = 0; race < 2; ++race) {
        for (int tracking = 0; tracking < 4; ++tracking) {
            run_case(race, tracking, false);
            run_case(race, tracking, true);
        }
    }
    return 0;
}
