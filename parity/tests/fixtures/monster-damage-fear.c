#include "angband.h"
#include "cave.h"
#include "message.h"
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-predicate.h"
#include "mon-timed.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

/* PINNED_DAMAGE_FEAR */

static void sample(uint32_t seed, int damage, int hp, int maxhp, int fear,
    enum monster_group_role role, int group_size, bool immune, bool tracked)
{
    struct monster_race race = { .name = "Lumen" };
    struct monster monster = { .midx = 1, .race = &race, .hp = hp, .maxhp = maxhp };
    monster.group_info[PRIMARY_GROUP].index = 1;
    monster.group_info[PRIMARY_GROUP].role = role;
    monster.m_timed[MON_TMD_FEAR] = fear;
    if (immune) rf_on(race.flags, RF_NO_FEAR);
    mflag_on(monster.mflag, MFLAG_VISIBLE);

    struct mon_group_list_entry entries[4] = { 0 };
    for (int i = 0; i < group_size; i++) {
        entries[i].midx = i + 1;
        entries[i].next = i + 1 < group_size ? &entries[i + 1] : NULL;
    }
    struct monster_group group = { .index = 1, .leader = 1, .member_list = entries };
    struct monster_group *groups[] = { NULL, &group };
    struct chunk chunk = { .monster_groups = groups };
    struct player_upkeep upkeep = { 0 };
    struct player participant = { .upkeep = &upkeep };
    if (tracked) upkeep.health_who = &monster;

    player = &participant;
    cave = &chunk;
    Rand_quick = true;
    Rand_value = seed;
    messages_init();
    bool acquired = monster_scared_by_damage(&monster, damage);
    show_monster_messages();
    printf("%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%" PRIu32 "\t%u\n",
        seed, damage, hp, maxhp, fear, role, group_size, immune, tracked, acquired,
        monster.m_timed[MON_TMD_FEAR], Rand_value, upkeep.redraw, (unsigned)messages_num());
    messages_free();
    cave = NULL;
    player = NULL;
}

int main(void)
{
    const uint32_t seeds[] = { 0, 17, 91, 1234, 100000, UINT32_MAX };
    puts("seed\tdamage\thp\tmaxhp\tfear\trole\tgroup_size\timmune\ttracked\tacquired\ttimer\trng\tredraw\tmessages");
    for (size_t i = 0; i < N_ELEMENTS(seeds); i++) {
        uint32_t seed = seeds[i];
        sample(seed, 3, 80, 120, 10, MON_GROUP_LEADER, 1, false, true);
        sample(seed, 10, 4, 120, 1, MON_GROUP_LEADER, 1, false, false);
        sample(seed, 0, 4, 120, 1, MON_GROUP_BODYGUARD, 1, true, true);
        sample(seed, 8, 0, 120, 0, MON_GROUP_LEADER, 1, false, true);
        sample(seed, 8, 8, 100, 0, MON_GROUP_MEMBER, 4, false, false);
        sample(seed, 12, 9, 100, 0, MON_GROUP_SERVANT, 4, false, true);
        sample(seed, 30, 25, 100, 0, MON_GROUP_BODYGUARD, 4, false, false);
        sample(seed, 30, 25, 100, 0, MON_GROUP_LEADER, 1, true, true);
        sample(seed, 12, 70, 100, 0, MON_GROUP_LEADER, 1, false, false);
        sample(seed, 55, 55, 100, 0, MON_GROUP_LEADER, 1, false, true);
    }
    return 0;
}
