/* The capture includes the pinned floor fixtures for a live level and player. */
#include "game-event.h"
#include "mon-desc.h"
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-timed.h"
#include "player-history.h"
#include "player-quest.h"
#include "player-timed.h"
#include "player-util.h"

enum damage_flags {
    TRACKED = 1u, INVISIBLE = 2u, UNIQUE = 4u, CAMOUFLAGED = 8u, ARENA = 16u,
    ARENA_FINISH = 32u, BLOODLUST = 64u, DESTROYED = 128u, SHAPED = 256u,
    TREASURE = 512u, MONARCH = 1024u,
};

static void record_event(game_event_type event, game_event_data *data, void *user)
{
    printf("E\t%d\n", (int)event);
}

static const game_event_type observed[] = { EVENT_SOUND, EVENT_INPUT_FLUSH, EVENT_MESSAGE };

static void run(const char *scenario, uint32_t seed, int hp, int damage, unsigned flags,
    const char *note)
{
    struct player *original = player;
    struct monster_lore *original_lore = l_list;
    struct monster_race catalog[] = {
        { .ridx = 0, .name = "Original", .base = lookup_monster_base("orc"),
            .level = 2, .mexp = 7, .speed = 115, .cur_num = 1, .max_num = 9 },
        { .ridx = 1, .name = "Lumen", .base = lookup_monster_base("orc"),
            .level = 2, .mexp = 7, .speed = 110, .cur_num = 1, .max_num = 9 },
    };
    struct monster_lore lore[2] = { { 0 } };
    int16_t timed[TMD_MAX] = { 0 };
    setup();
    actor.quests = mem_zalloc(z_info->quest_max * sizeof(*actor.quests));
    open_square(start);
    open_square(left);
    l_list = lore;
    for (actor.race = races; actor.race->ridx != 0; actor.race = actor.race->next) {}
    for (actor.class = classes; actor.class->cidx != 0; actor.class = actor.class->next) {}
    actor.shape = lookup_player_shape("normal");
    actor.timed = timed;
    actor.lev = 3;
    actor.max_lev = 3;
    actor.exp = 30;
    actor.max_exp = 30;
    actor.exp_frac = 40000;
    actor.expfact = 100;
    actor.total_energy = 300;
    actor.grid = left;
    actor.mhp = 100;
    actor.chp = 80;
    for (int i = 0; i < STAT_MAX; ++i) actor.stat_cur[i] = actor.stat_max[i] = 10;
    actor.player_hp[2] = 100;
    actor.opts.opt[OPT_use_sound] = true;
    actor.timed[TMD_COVERTRACKS] = 18;
    if (flags & BLOODLUST) actor.timed[TMD_BLOODLUST] = 6;
    upkeep.arena_level = (flags & ARENA) != 0;
    Rand_value = seed;

    struct monster *mon = cave_monster(cave, 7);
    *mon = (struct monster){ .midx = 7, .grid = start, .race = &catalog[1], .hp = hp,
        .maxhp = 50, .mspeed = 110 };
    if (flags & UNIQUE) rf_on(catalog[1].flags, RF_UNIQUE);
    if (flags & MONARCH) catalog[1].base = lookup_monster_base("Morgoth");
    if (flags & DESTROYED) rf_on(catalog[1].flags, RF_UNDEAD);
    if (flags & SHAPED) mon->original_race = &catalog[0];
    if (flags & TRACKED) upkeep.health_who = mon;
    if (!(flags & INVISIBLE)) mflag_on(mon->mflag, MFLAG_VISIBLE);
    if (flags & CAMOUFLAGED) mflag_on(mon->mflag, MFLAG_CAMOUFLAGE);
    mon->m_timed[MON_TMD_SLEEP] = 4;
    mon->m_timed[MON_TMD_HOLD] = 3;
    cave->squares[start.y][start.x].mon = mon->midx;
    cave->mon_max = 8;
    cave->mon_cnt = 1;
    monster_group_assign(cave, mon, mon->group_info, false);
    if (flags & TREASURE) {
        struct object *money = item(GOLD, 1, false);
        money->pval = 31;
        money->origin = ORIGIN_DROP;
        CHECK(monster_carry(cave, mon, money));
    }
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_add_handler(observed[i], record_event, NULL);
    }

    printf("C\t%s\t%" PRIu32 "\t%d\t%d\t%u\t%s\t!\n", scenario, seed, hp, damage, flags,
        note ? note : "-");
    bool fear = true;
    bool defeated = mon_take_hit(mon, &actor, damage, &fear, note);
    if (flags & ARENA_FINISH) kill_arena_monster(mon);
    show_monster_messages();
    printf("R\t%u\t%u\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%u\t%" PRIu32 "\t%" PRIu32 "\n",
        defeated, mon->race != NULL, mon->hp, mon->m_timed[MON_TMD_SLEEP],
        mon->m_timed[MON_TMD_HOLD], mon->m_timed[MON_TMD_FEAR], fear,
        mflag_has(mon->mflag, MFLAG_AWARE), mflag_has(mon->mflag, MFLAG_CAMOUFLAGE),
        upkeep.generate_level, upkeep.redraw, Rand_value);
    printf("N\t%d\n", randint0(100000));
    printf("P\t%d\t%u\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%u\n",
        actor.exp, (unsigned)actor.exp_frac, timed[TMD_COVERTRACKS], timed[TMD_BLOODLUST],
        timed[TMD_CONFUSED], timed[TMD_IMAGE], lore[0].pkills, lore[1].pkills,
        lore[1].tkills, catalog[1].max_num);
    struct object *floor = square_object(cave, start);
    printf("G\t%d\t%d\t%u\t%u\n", floor ? floor->pval : 0, floor ? floor->origin : 0,
        cave->mon_cnt, upkeep.health_who == mon);
    for (size_t i = 0; i < actor.hist.next; ++i) {
        printf("H\t%s\t!\n", actor.hist.entries[i].event);
    }
    for (int i = messages_num() - 1; i >= 0; --i) {
        printf("M\t%u\t%s\t!\n", (unsigned)message_type(i), message_str(i));
    }

    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_remove_handler(observed[i], record_event, NULL);
    }
    history_clear(&actor);
    mem_free(actor.quests);
    teardown();
    player = original;
    l_list = original_lore;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    messages_free();
    run("zero", 17, 15, 0, TRACKED, NULL);
    run("exact", 17, 9, 9, TRACKED, NULL);
    run("fear", 91, 24, 21, 0, NULL);
    run("camouflaged", 17, 15, 5, CAMOUFLAGED, NULL);
    run("ordinary", 17, 9, 10, TRACKED, NULL);
    run("invisible", 17, 9, 10, INVISIBLE, NULL);
    run("destroyed", 17, 9, 10, DESTROYED, NULL);
    run("missile", 17, 9, 10, 0, " falls!");
    run("spell", 17, 9, 10, 0, " ");
    run("unique", 17, 9, 10, UNIQUE | INVISIBLE, NULL);
    run("monarch", 17, 9, 10, UNIQUE | MONARCH, NULL);
    run("shape-death", 17, 9, 10, SHAPED, NULL);
    run("arena", 17, 9, 10, TRACKED | ARENA, NULL);
    run("arena-finish", 17, 9, 10, TRACKED | ARENA | ARENA_FINISH, NULL);
    run("bloodlust", 2, 9, 10, BLOODLUST, NULL);
    run("bloodlust-timers", 724, 9, 10, BLOODLUST, NULL);
    run("treasure", 17, 9, 10, TREASURE, NULL);
    messages_init();
    cleanup_angband();
    return 0;
}
