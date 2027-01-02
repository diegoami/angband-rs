/* The capture includes the pinned floor fixtures for a live level and player. */
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-timed.h"

static struct feature terrain_features[FEAT_MAX];

enum terrain_damage_flags {
    UNIQUE = 1, ARENA = 2, TRACKED = 8, SHAPED = 16,
    FIERY = 32, FIRE_IMMUNE = 64, COLD_IMMUNE = 128,
};

static void take_terrain_damage(const char *scenario, uint32_t seed, int hp, int fear, unsigned flags)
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
        .maxhp = 250, .mspeed = 110 };
    if (flags & UNIQUE) rf_on(catalog[1].flags, RF_UNIQUE);
    if (flags & FIRE_IMMUNE) rf_on(catalog[1].flags, RF_IM_FIRE);
    if (flags & COLD_IMMUNE) rf_on(catalog[1].flags, RF_IM_COLD);
    if (flags & SHAPED) {
        rf_on(catalog[0].flags, RF_IM_FIRE);
        mon->original_race = &catalog[0];
    }
    if (flags & TRACKED) upkeep.health_who = mon;
    mflag_on(mon->mflag, MFLAG_VISIBLE);
    mon->m_timed[MON_TMD_SLEEP] = 4;
    mon->m_timed[MON_TMD_FEAR] = fear;
    if (flags & FIERY) cave->squares[start.y][start.x].feat = FEAT_LAVA;
    cave->squares[start.y][start.x].mon = mon->midx;
    cave->mon_max = 8;
    cave->mon_cnt = 1;
    monster_group_assign(cave, mon, mon->group_info, false);
    int group = mon->group_info[PRIMARY_GROUP].index;
    monster_take_terrain_damage(mon);
    show_monster_messages();
    const char *latest = message_str(0);
    const char *prior = message_str(1);
    printf("%s\t%" PRIu32 "\t%u\t%d\t%d\t%d\t%u\t%d\t%u\t%u\t%u\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32 "\t%u\t%s\t%s\n",
        scenario, seed, (unsigned)(mon->race == NULL), mon->hp, mon->m_timed[MON_TMD_SLEEP],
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
    f_info = terrain_features;
    flag_on(terrain_features[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(terrain_features[FEAT_FLOOR].flags, TF_SIZE, TF_OBJECT);
    flag_on(terrain_features[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    flag_on(terrain_features[FEAT_FLOOR].flags, TF_SIZE, TF_PASSABLE);
    terrain_features[FEAT_LAVA] = terrain_features[FEAT_FLOOR];
    terrain_features[FEAT_LAVA].resist_flag = RF_IM_COLD;
    flag_on(terrain_features[FEAT_LAVA].flags, TF_SIZE, TF_FIERY);
    const uint32_t seeds[] = { 0, 17, 91, 1234, 100000, UINT32_MAX };
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) {
        uint32_t seed = seeds[i];
        take_terrain_damage("harmless", seed, 40, 0, 0);
        take_terrain_damage("fire-immune", seed, 40, 0, FIERY | FIRE_IMMUNE);
        take_terrain_damage("cold-immune", seed, 250, 0, FIERY | COLD_IMMUNE);
        take_terrain_damage("survival", seed, 220, 10, FIERY | TRACKED);
        take_terrain_damage("lethal", seed, 40, 0, FIERY | TRACKED);
        take_terrain_damage("unique", seed, 40, 0, FIERY | UNIQUE);
        take_terrain_damage("arena", seed, 40, 0, FIERY | ARENA);
        take_terrain_damage("shape-death", seed, 40, 0, FIERY | SHAPED | TRACKED);
    }
    return EXIT_SUCCESS;
}
