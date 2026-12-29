#include "angband.h"
#include "init.h"
#include "mon-spell.h"
#include "monster.h"
#include "project.h"

static void capture_spells(int race_id, const struct monster_race *race)
{
    for (int spell = -1; spell <= RSF_MAX; ++spell) {
        bool valid = spell > RSF_NONE && spell < RSF_MAX;
        if (valid && !monster_spell_by_index(spell)) continue;
        for (int known = 0; known <= 1; ++known) {
            int damage = mon_spell_lore_damage(spell, race, known);
            int next = (int)randint0(100000);
            printf("spell\t%d\t%d\t%d\t%d\t%d\t%d\n", race_id, spell, known,
                valid && mon_spell_is_innate(spell), damage, next);
        }
    }
}

static void capture_breath(void)
{
    for (int i = 0; i < z_info->projection_max; ++i) {
        const struct projection *projection = &projections[i];
        int divisor = projection->divisor;
        if (divisor <= 0) continue;
        int cap = projection->damage_cap * divisor;
        const int health[] = { 0, divisor - 1, divisor, cap - 1, cap, cap + divisor };
        for (size_t j = 0; j < N_ELEMENTS(health); ++j) {
            printf("breath\t%d\t%d\t%d\n", i, health[j], breath_dam(i, health[j]));
        }
    }
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    state_i = 0;
    Rand_state_init(0x62fa68efU);
    Rand_quick = false;

    struct monster_race synthetic = { .avg_hp = 9000, .spell_power = 112, .level = 52 };
    synthetic.blow = mem_zalloc(z_info->mon_blows_max * sizeof(*synthetic.blow));
    for (int i = 0; i < z_info->mon_blows_max; ++i) {
        synthetic.blow[i].dice = (random_value){ .base = 1 + i, .dice = 1 + i, .sides = 4 + i, .m_bonus = i };
    }
    capture_spells(0, &synthetic);
    mem_free(synthetic.blow);
    const int races[] = { 1, 97, 225, 373, 506, 622 };
    for (size_t i = 0; i < N_ELEMENTS(races); ++i) capture_spells(races[i], &r_info[races[i]]);
    capture_breath();
    cleanup_angband();
    return 0;
}
