#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "player-timed.h"
#include "player-util.h"

#include <inttypes.h>

enum modifiers {
    SHOW_DAMAGE = 1u,
    FREE_ACTION = 2u,
    CONFUSION_PROTECTION = 4u,
    FLAT_REDUCTION = 8u,
    PERCENT_REDUCTION = 16u,
    INVULNERABLE = 32u,
};

static const game_event_type observed[] = { EVENT_INPUT_FLUSH, EVENT_MESSAGE, EVENT_BELL };

static void record_event(game_event_type event, game_event_data *data, void *user)
{
    printf("E\t%d\n", (int)event);
}

static void run(const char *scenario, int flags, int chance, int amount,
    uint32_t seed, int hp, unsigned modifiers)
{
    struct player *original = player;
    struct object known = { 0 };
    struct player_upkeep upkeep = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct player actor = {
        .upkeep = &upkeep, .obj_k = &known, .timed = timed,
        .lev = 1, .mhp = 100, .chp = hp, .chp_frac = 13,
        .grid = { 1, 1 }, .total_winner = 1,
    };
    for (actor.race = races; actor.race->ridx != 0; actor.race = actor.race->next) {}
    for (actor.class = classes; actor.class->cidx != 0; actor.class = actor.class->next) {}
    actor.shape = lookup_player_shape("normal");
    for (int i = 0; i < STAT_MAX; ++i) {
        actor.stat_cur[i] = 11 + i;
        actor.stat_max[i] = 16 + i;
        actor.stat_map[i] = i;
    }
    actor.player_hp[0] = 100;
    actor.cave = cave_new(3, 3);
    actor.opts.opt[OPT_show_damage] = (modifiers & SHOW_DAMAGE) != 0;
    if (modifiers & FREE_ACTION) of_on(actor.state.flags, OF_FREE_ACT);
    if (modifiers & CONFUSION_PROTECTION) of_on(actor.state.flags, OF_PROT_CONF);
    if (modifiers & FLAT_REDUCTION) actor.state.dam_red = 50;
    if (modifiers & PERCENT_REDUCTION) actor.state.perc_dam_red = 35;
    if (modifiers & INVULNERABLE) actor.timed[TMD_INVULN] = 10;
    player = &actor;
    messages_init();
    Rand_quick = true;
    Rand_value = seed;
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_add_handler(observed[i], record_event, NULL);
    }

    printf("C\t%s\t%d\t%d\t%d\t%" PRIu32 "\t%d\t%u\n",
        scenario, flags, chance, amount, seed, hp, modifiers);
    player_over_exert(&actor, flags, chance, amount);
    printf("R\t%d\t%u\t%d\t%u\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32 "\t%s\t!\n",
        actor.chp, (unsigned)actor.chp_frac, actor.is_dead, (unsigned)actor.total_winner,
        upkeep.update, upkeep.redraw, Rand_value, actor.died_from);
    printf("T\t%d\t%d\t%d\t%d\t%d\t%d\n", timed[TMD_PARALYZED], timed[TMD_SCRAMBLE],
        timed[TMD_CUT], timed[TMD_CONFUSED], timed[TMD_IMAGE], timed[TMD_SLOW]);
    for (int i = 0; i < STAT_MAX; ++i) {
        printf("S\t%d\t%d\t%d\t%d\n", i, actor.stat_cur[i], actor.stat_max[i], actor.stat_map[i]);
    }
    for (int i = messages_num() - 1; i >= 0; --i) {
        printf("M\t%u\t%s\t!\n", (unsigned)message_type(i), message_str(i));
    }

    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_remove_handler(observed[i], record_event, NULL);
    }
    messages_free();
    cave_free(actor.cave);
    player = original;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    cave = cave_new(3, 3);
    messages_free();
    const int all = PY_EXERT_CON | PY_EXERT_FAINT | PY_EXERT_SCRAMBLE | PY_EXERT_CUT |
        PY_EXERT_CONF | PY_EXERT_HALLU | PY_EXERT_SLOW | PY_EXERT_HP;
    run("negative", all, -1, 9, 17, 80, 0);
    run("zero", all, 0, 9, 17, 80, 0);
    run("no-flags", 0, 100, 9, 17, 80, 0);
    run("constitution-low", PY_EXERT_CON, 49, 9, 20, 80, 0);
    run("constitution-high", PY_EXERT_CON, 100, 9, 17, 80, 0);
    run("constitution-permanent", PY_EXERT_CON, 100, 9, 20, 80, 0);
    run("faint-free-action", PY_EXERT_FAINT, 100, 9, 17, 80, FREE_ACTION);
    run("scramble", PY_EXERT_SCRAMBLE, 100, 9, 17, 80, 0);
    run("cut", PY_EXERT_CUT, 100, 9, 17, 80, 0);
    run("confusion", PY_EXERT_CONF, 100, 9, 17, 80, 0);
    run("confusion-protected", PY_EXERT_CONF, 100, 9, 17, 80, CONFUSION_PROTECTION);
    run("hallucination", PY_EXERT_HALLU, 100, 9, 17, 80, 0);
    run("slowing", PY_EXERT_SLOW, 100, 9, 17, 80, FREE_ACTION);
    run("hp", PY_EXERT_HP, 100, 27, 17, 80, 0);
    run("hp-visible-percent", PY_EXERT_HP, 100, 27, 17, 80, SHOW_DAMAGE | PERCENT_REDUCTION);
    run("hp-absorbed", PY_EXERT_HP, 100, 27, 17, 80, SHOW_DAMAGE | FLAT_REDUCTION);
    run("hp-invulnerable", PY_EXERT_HP, 100, 27, 17, 80, SHOW_DAMAGE | INVULNERABLE);
    run("hp-lethal", PY_EXERT_HP, 100, 27, 17, 0, SHOW_DAMAGE);
    run("all", all, 100, 17, 2026, 80, SHOW_DAMAGE);
    run("partial", all, 41, 17, 65535, 80, SHOW_DAMAGE);
    cave_free(cave);
    cave = NULL;
    messages_init();
    cleanup_angband();
    return 0;
}
