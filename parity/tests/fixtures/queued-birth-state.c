/* Exercise queued birth state transitions against the pinned C test core. */
#include "angband.h"
#include "cmd-core.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "player.h"
#include "player-birth.h"
#include "z-rand.h"

static char events[4096];
static size_t used;

static void record_event(game_event_type event, game_event_data *data, void *user) {
    (void) user;
    used += strnfmt(events + used, sizeof(events) - used, "%s%d", used ? "," : "", event);
    if (event == EVENT_ENTER_BIRTH) {
        used += strnfmt(events + used, sizeof(events) - used, ":%d", data->flag);
    }
    if (event == EVENT_BIRTHPOINTS) {
        used += strnfmt(events + used, sizeof(events) - used, ":%d", data->birthpoints.remaining);
        for (int i = 0; i < STAT_MAX; ++i) {
            used += strnfmt(events + used, sizeof(events) - used, ":%d:%d",
                data->birthpoints.points[i], data->birthpoints.inc_points[i]);
        }
    }
}

static void record(const char *id) {
    printf("%s\t%u\t%u\t%u\t%d\t%d\t%d\t%d\t%d\t%d\t%s", id,
        player->race->ridx, player->class->cidx, state_i, player->age, player->chp,
        player->csp, player->au_birth, player->ht, player->wt, used ? events : "-");
    for (int i = 0; i < STAT_MAX; ++i) printf("\t%d", player->stat_birth[i]);
    putchar('\n');
    used = 0;
}

int main(int argc, char **argv) {
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    Rand_value = 0;
    state_i = 0;
    Rand_state_init(777);
    Rand_quick = false;

    const game_event_type observed[] = {
        EVENT_ENTER_BIRTH, EVENT_BIRTHPOINTS, EVENT_GOLD, EVENT_AC, EVENT_HP, EVENT_STATS
    };
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_add_handler(observed[i], record_event, NULL);
    }
    puts("case\trace\tclass\trng-index\tage\tchp\tcsp\tgold\theight\tweight\tevents\tstr\tint\twis\tdex\tcon");
    struct command choose = {0};
    do_cmd_birth_init(NULL);
    record("init");
    do_cmd_birth_reset(NULL);
    record("reset");
    cmd_set_arg_choice(&choose, "choice", 2);
    do_cmd_choose_race(&choose);
    record("race");
    cmd_set_arg_choice(&choose, "choice", 1);
    do_cmd_choose_class(&choose);
    record("class");
    do_cmd_refresh_stats(NULL);
    record("refresh");
    cmd_set_arg_choice(&choose, "choice", 0);
    do_cmd_reset_stats(&choose);
    record("points-reset");
    cmd_set_arg_choice(&choose, "choice", STAT_STR);
    do_cmd_buy_stat(&choose);
    record("buy");
    do_cmd_sell_stat(&choose);
    record("sell");
    cmd_set_arg_choice(&choose, "choice", 1);
    do_cmd_reset_stats(&choose);
    record("points-generate");
    do_cmd_prev_stats(NULL);
    record("no-previous");
    do_cmd_roll_stats(NULL);
    record("roll");
    do_cmd_refresh_stats(NULL);
    record("rolled-refresh");
    cmd_set_arg_choice(&choose, "choice", STAT_STR);
    do_cmd_buy_stat(&choose);
    do_cmd_sell_stat(&choose);
    record("rolled-points");
    do_cmd_prev_stats(NULL);
    record("previous");
    my_strcpy(player->full_name, "Tester IV", sizeof(player->full_name));
    do_cmd_birth_init(NULL);
    record("quickstart-init");
    do_cmd_birth_reset(NULL);
    record("quickstart-reset");
    printf("next\t%d\n", randint0(100000));
    cleanup_angband();
    return 0;
}
