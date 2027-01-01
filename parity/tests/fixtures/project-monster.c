#include <sys/wait.h>
#include <unistd.h>
#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-lore.h"
#include "mon-make.h"
#include "mon-msg.h"
#include "mon-predicate.h"
#include "mon-util.h"
#include "player-birth.h"
#include "project.h"
#include "source.h"
#include "z-rand.h"

void thrust_away(struct loc centre, struct loc target, int grids_away);

#define SIDE 40
#define SCENARIOS 7

static struct monster *add_monster(const char *name, struct loc grid, int hp)
{
    struct monster_group_info info = { 0, 0 };
    struct monster_race *race = lookup_monster(name);
    if (!race) exit(5);
    if (!place_new_monster(cave, grid, race, false, false, info, ORIGIN_DROP))
        exit(6);
    struct monster *mon = square_monster(cave, grid);
    mon->hp = mon->maxhp = hp;
    return mon;
}

static void build_level(void)
{
    cave = cave_new(SIDE, SIDE);
    player->cave = cave_new(SIDE, SIDE);
    for (int y = 0; y < SIDE; ++y)
        for (int x = 0; x < SIDE; ++x) {
            bool edge = !y || !x || y == SIDE - 1 || x == SIDE - 1;
            cave->squares[y][x].feat = edge ? FEAT_PERM : FEAT_FLOOR;
        }
    cave->depth = player->depth = 10;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;
}

static void describe(void)
{
    show_monster_messages();
    printf("\t%ld\t%d\t%d\t%d,%d\t%u\t%d",
        (long)player->exp, player->lev, player->chp, player->grid.x,
        player->grid.y, player->upkeep->redraw, cave->mon_cnt);
    for (int i = 1; i < cave_monster_max(cave); ++i) {
        struct monster *mon = cave_monster(cave, i);
        if (!mon->race) continue;
        printf("\t%d:%u:%d:%d,%d:%d%d:", i, mon->race->ridx, mon->hp,
            mon->grid.x, mon->grid.y, mflag_has(mon->mflag, MFLAG_AWARE),
            mflag_has(mon->mflag, MFLAG_VISIBLE));
        for (int t = 0; t < MON_TMD_MAX; ++t) printf("%d,", mon->m_timed[t]);
    }
    printf("\t%d\t%u", randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
}

static void reseed(void)
{
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;
}

static void project_case(int typ, int scenario)
{
    static const char *names[SCENARIOS] = {
        "kobold", "skeleton kobold", "baby blue dragon", "cave orc",
        "cave spider", "Grip, Farmer Maggot's Dog", "great wyrm of balance" };
    build_level();
    struct monster *mon = add_monster(names[scenario], loc(25, 20),
        scenario == 6 ? 500 : 30);
    struct monster *caster = add_monster("kobold", loc(22, 20), 20);
    struct monster_race *race = mon->race;
    struct trap *no_trap = NULL;
    struct source origin = source_trap(no_trap);
    int dam = 12, flg = PROJECT_KILL, r = 0;
    if (scenario != 3) mflag_on(mon->mflag, MFLAG_VISIBLE);
    if (scenario == 1) { origin = source_player(); flg |= PROJECT_AWARE; }
    if (scenario == 2) {
        origin = source_player();
        dam = 200;
        player->opts.opt[OPT_show_damage] = true;
        player->upkeep->health_who = mon;
    }
    if (scenario == 3) { origin = source_monster(caster->midx); dam = 60; flg |= PROJECT_SAFE; }
    if (scenario == 4) {
        origin = source_player();
        dam = 24;
        r = 1;
        pf_on(player->state.pflags, PF_CHARM);
        player->upkeep->monster_race = race;
    }
    if (scenario == 5) { origin = source_player(); dam = 100; flg |= PROJECT_STOP; }
    if (scenario == 6) { origin = source_player(); dam = 60; }
    reseed();
    bool did_hit = false, obvious = false;
    project_m(origin, loc(25 - r, 20), r, loc(25, 20), dam, typ, flg,
        &did_hit, &obvious);
    printf("p%d.%d\t%d%d\t", typ, scenario, did_hit, obvious);
    struct monster_lore *lore = get_lore(race);
    for (size_t i = 0; i < RF_SIZE; ++i) printf("%02x", lore->flags[i]);
    putchar('\t');
    for (size_t i = 0; i < RSF_SIZE; ++i) printf("%02x", lore->spell_flags[i]);
    describe();
}

static void thrust_case(int which)
{
    build_level();
    struct monster *mon = add_monster("kobold", loc(25, 20), 30);
    struct loc centre = loc(24, 20), target = loc(25, 20);
    int grids = 4;
    (void)mon;
    if (which == 1)
        for (int y = 17; y <= 23; ++y) cave->squares[y][27].feat = FEAT_GRANITE;
    if (which == 2) add_monster("cave orc", loc(26, 20), 30);
    if (which == 3) { add_monster("kobold", loc(26, 20), 30); centre = target; }
    if (which >= 4) {
        centre = loc(19, 20);
        target = player->grid;
        grids = 3;
    }
    if (which == 5) cave->squares[20][23].feat = FEAT_LAVA;
    if (which == 5)
        for (int y = 19; y <= 21; y += 2) cave->squares[y][23].feat = FEAT_LAVA;
    if (which == 6)
        for (int y = 19; y <= 21; ++y) cave->squares[y][21].feat = FEAT_RUBBLE;
    if (which == 7) {
        cave->squares[20][26].feat = FEAT_PASS_RUBBLE;
        cave->squares[19][26].feat = cave->squares[21][26].feat = FEAT_GRANITE;
    }
    reseed();
    thrust_away(centre, target, grids);
    printf("t%d", which);
    describe();
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    player->opts.opt[OPT_birth_start_kit] = true;
    player->opts.opt[OPT_birth_know_runes] = false;
    player->opts.opt[OPT_birth_know_flavors] = false;
    Rand_state_init(17);
    Rand_quick = false;
    if (!player_make_simple(NULL, NULL, "M6Fixture")) return 2;

    for (int n = 0; n < PROJ_MAX * SCENARIOS + 8; ++n) {
        fflush(stdout);
        pid_t child = fork();
        if (child < 0) return 7;
        if (!child) {
            if (n < PROJ_MAX * SCENARIOS)
                project_case(n / SCENARIOS, n % SCENARIOS);
            else
                thrust_case(n - PROJ_MAX * SCENARIOS);
            fflush(stdout);
            _exit(0);
        }
        int status = 0;
        waitpid(child, &status, 0);
        if (!WIFEXITED(status) || WEXITSTATUS(status)) {
            fprintf(stderr, "case %d failed: %d\n", n, status);
            return 8;
        }
    }
    return 0;
}
