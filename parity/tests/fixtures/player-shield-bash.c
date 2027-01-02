/* The capture includes the pinned floor fixtures for a live level and player. */
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-timed.h"
#include "obj-gear.h"
#include "obj-util.h"
#include "player-calcs.h"
#include "player-timed.h"

/* PINNED_SHIELD_BASH */

static void run_bash(int mode, uint32_t seed)
{
    struct player *original = player;
    struct monster_lore *original_lore = l_list;
    struct monster_lore lore[2] = { { 0 } };
    struct monster_race race = { .ridx = 1, .name = "Lumen", .base = lookup_monster_base("orc"),
        .level = mode == 1 ? 4 : 30, .speed = 110, .cur_num = 1, .max_num = 9 };
    struct object shield = { .dd = mode == 8 ? 0 : 4, .ds = 6, .weight = 70, .number = 1 };
    struct object weapon = { .dd = mode == 3 ? 1 : 8, .ds = mode == 3 ? 2 : 8, .number = 1 };
    struct equip_slot slots[] = {
        { .type = EQUIP_WEAPON, .name = "weapon", .obj = mode == 3 || mode == 4 ? &weapon : NULL },
        { .type = EQUIP_SHIELD, .name = "arm", .obj = mode == 0 ? NULL : &shield },
    };
    int16_t timed[TMD_MAX] = { 0 };
    bool fear = true;

    setup();
    open_square(start);
    open_square(left);
    l_list = lore;
    for (actor.race = races; actor.race->ridx != 0; actor.race = actor.race->next) {}
    for (actor.class = classes; actor.class->cidx != 0; actor.class = actor.class->next) {}
    actor.timed = timed;
    actor.body.count = N_ELEMENTS(slots);
    actor.body.slots = slots;
    actor.lev = 28;
    actor.max_lev = 28;
    actor.wt = 182;
    actor.grid = left;
    actor.state.skills[SKILL_TO_HIT_MELEE] = mode == 5 ? 2200 : 550;
    actor.state.num_blows = 335;
    actor.state.stat_ind[STAT_STR] = mode == 8 ? 0 : 22;
    actor.state.stat_ind[STAT_DEX] = mode == 7 ? 0 : 22;
    actor.opts.opt[OPT_show_damage] = (mode & 1) != 0;
    timed[TMD_COVERTRACKS] = 18;
    upkeep.total_weight = 800;
    upkeep.energy_use = 11;
    upkeep.arena_level = mode == 6;

    struct monster *mon = cave_monster(cave, 7);
    *mon = (struct monster){ .midx = 7, .grid = start, .race = &race,
        .hp = mode == 6 ? 4 : 260, .maxhp = 260, .mspeed = 110 };
    if (mode == 7) {
        rf_on(race.flags, RF_NO_STUN);
        rf_on(race.flags, RF_NO_CONF);
    }
    mflag_on(mon->mflag, MFLAG_VISIBLE);
    mon->m_timed[MON_TMD_SLEEP] = 4;
    mon->m_timed[MON_TMD_HOLD] = 3;
    cave->squares[start.y][start.x].mon = mon->midx;
    cave->mon_max = 8;
    cave->mon_cnt = 1;
    upkeep.health_who = mon;
    monster_group_assign(cave, mon, mon->group_info, false);
    Rand_value = seed;

    bool defeated = attempt_shield_bash(&actor, mon, &fear);
    show_monster_messages();
    printf("%d\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%d\t%d\t%d\t%d",
        mode, seed, defeated, mon->hp, fear, mon->m_timed[MON_TMD_SLEEP],
        mon->m_timed[MON_TMD_HOLD], mon->m_timed[MON_TMD_STUN], mon->m_timed[MON_TMD_CONF],
        upkeep.energy_use, upkeep.redraw, upkeep.generate_level, timed[TMD_COVERTRACKS],
        randint0(100000), messages_num());
    for (int i = messages_num() - 1; i >= 0; --i) {
        printf("\t%u:%s", (unsigned)message_type(i), message_str(i));
    }
    putchar('\n');

    teardown();
    player = original;
    l_list = original_lore;
}

int main(int argc, char **argv)
{
    const uint32_t seeds[] = { 1, 2, 17, 47, 123, 837, 12345 };
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    messages_free();
    puts("mode\tseed\tdefeated\thp\tfear\tsleep\thold\tstun\tconfusion\tenergy\tredraw\tgenerate\tcovertracks\tnext_rng\tmessages");
    for (int mode = 0; mode <= 8; ++mode) {
        for (size_t seed = 0; seed < N_ELEMENTS(seeds); ++seed) run_bash(mode, seeds[seed]);
    }
    messages_init();
    cleanup_angband();
    return 0;
}
