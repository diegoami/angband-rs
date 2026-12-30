/* The capture includes the pinned floor fixtures for a live level and player. */
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-timed.h"

enum damage_flags { UNIQUE = 1, ARENA = 2, CAMOUFLAGED = 4, TRACKED = 8, SHAPED = 16 };

static void take_hit(const char *scenario, uint32_t seed, int hp, int damage,
    int fear, int hurt_msg, unsigned flags)
{
    struct monster_pain pain = { .messages = {
        "twitch[es|].", "wince[s|].", "flinch[es|].", "stagger[s|].",
        "shake[s|].", "reel[s|].", "tremble[s|].",
    } };
    struct monster_base base_mon = { .pain = &pain };
    struct monster_race catalog[] = {
        { .ridx = 0, .name = "Original", .base = &base_mon, .speed = 115, .cur_num = 1 },
        { .ridx = 1, .name = "Lumen", .base = &base_mon, .speed = 110, .cur_num = 1 },
    };
    struct monster_lore lore[2] = { { 0 } };
    setup();
    open_square(start);
    l_list = lore;
    Rand_value = seed;
    upkeep.arena_level = (flags & ARENA) != 0;
    struct monster *mon = cave_monster(cave, 7);
    *mon = (struct monster){ .midx = 7, .grid = start, .race = &catalog[1], .hp = hp,
        .maxhp = 50, .mspeed = 110 };
    if (flags & UNIQUE) rf_on(catalog[1].flags, RF_UNIQUE);
    if (flags & SHAPED) mon->original_race = &catalog[0];
    if (flags & TRACKED) upkeep.health_who = mon;
    mflag_on(mon->mflag, MFLAG_VISIBLE);
    if (flags & CAMOUFLAGED) mflag_on(mon->mflag, MFLAG_CAMOUFLAGE);
    mon->m_timed[MON_TMD_SLEEP] = 4;
    mon->m_timed[MON_TMD_FEAR] = fear;
    cave->squares[start.y][start.x].mon = mon->midx;
    cave->mon_max = 8;
    cave->mon_cnt = 1;
    monster_group_assign(cave, mon, mon->group_info, false);
    int group = mon->group_info[PRIMARY_GROUP].index;
    bool died = mon_take_nonplayer_hit(damage, mon, hurt_msg, MON_MSG_DISINTEGRATES);
    show_monster_messages();
    const char *latest = message_str(0);
    const char *prior = message_str(1);
    printf("%s\t%" PRIu32 "\t%u\t%d\t%d\t%d\t%u\t%d\t%u\t%u\t%u\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32 "\t%u\t%s\t%s\n",
        scenario, seed, (unsigned)died, mon->hp, mon->m_timed[MON_TMD_SLEEP],
        mon->m_timed[MON_TMD_FEAR], (unsigned)mflag_has(mon->mflag, MFLAG_AWARE),
        cave->squares[start.y][start.x].mon, (unsigned)cave->mon_cnt,
        (unsigned)(monster_group_by_index(cave, group) != NULL),
        (unsigned)(upkeep.health_who == mon), Rand_value, upkeep.redraw, upkeep.notice,
        (unsigned)messages_num(), *latest ? latest : "-", *prior ? prior : "-");
    l_list = NULL;
    teardown();
}

int main(void)
{
    z_info = &bounds;
    k_info = kinds;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_OBJECT);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_PASSABLE);
    const uint32_t seeds[] = { 0, 17, 91, 1234, 100000, UINT32_MAX };
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) {
        uint32_t seed = seeds[i];
        take_hit("lethal", seed, 9, 10, 0, MON_MSG_NONE, TRACKED);
        take_hit("exact", seed, 9, 9, 0, MON_MSG_CATCH_FIRE, TRACKED);
        take_hit("unique", seed, 9, 15, 0, MON_MSG_CATCH_FIRE, UNIQUE);
        take_hit("arena", seed, 9, 15, 0, MON_MSG_CATCH_FIRE, ARENA);
        take_hit("camouflaged", seed, 15, 5, 10, MON_MSG_CATCH_FIRE, CAMOUFLAGED);
        take_hit("pain", seed, 40, 8, 0, MON_MSG_NONE, 0);
        take_hit("zero", seed, 40, 0, 0, MON_MSG_NONE, 0);
        take_hit("already-afraid", seed, 15, 1, 5, MON_MSG_CATCH_FIRE, 0);
        take_hit("shape-death", seed, 9, 10, 0, MON_MSG_NONE, SHAPED | TRACKED);
    }
    return EXIT_SUCCESS;
}
