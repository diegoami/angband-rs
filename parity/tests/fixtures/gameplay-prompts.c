#include "angband.h"
#include "game-event.h"
#include "game-input.h"
#include "message.h"

static const char *check_prompt;
static const char *quantity_prompt;
static bool check_answer;
static int checks;
static int quantity_max;
static int quantities;
static int dirs;
static int debug_calls;
static int flushes;
static int ability_calls;
static int ability_count;
static char debug_order[8];
static size_t debug_step;

static bool check(const char *prompt) {
    ++checks;
    debug_order[debug_step++] = 'c';
    check_prompt = prompt;
    return check_answer;
}

static int quantity(const char *prompt, int max) {
    ++quantities;
    quantity_prompt = prompt;
    quantity_max = max;
    return max - 1;
}

static bool aim(int *dir) {
    ++dirs;
    if (dir && check_answer) *dir = 6;
    return check_answer;
}

static bool debug(void) {
    ++debug_calls;
    debug_order[debug_step++] = 'd';
    return check_answer;
}

static void observed_flush(game_event_type event, game_event_data *data, void *user) {
    ++flushes;
    debug_order[debug_step++] = 'f';
}

static void observed_message(game_event_type event, game_event_data *data, void *user) {
    debug_order[debug_step++] = 'm';
}

static void abilities(struct player_ability *list, int count) {
    ++ability_calls;
    ability_count = count;
}

static const char *optional(const char *value) {
    return value ? value : "<null>";
}

int main(void) {
    putchar('#');
    puts("mode\tprompt\tcheck\tquantity\taim\tdebug\tabilities");
    const char *prompts[] = { NULL, "", "Drop your Lantern? ", "Choose quantity: " };
    for (int mode = 0; mode < 4; ++mode) {
        get_check_hook = mode ? check : NULL;
        get_quantity_hook = mode ? quantity : NULL;
        get_aim_dir_hook = mode ? aim : NULL;
        confirm_debug_hook = mode == 3 ? debug : NULL;
        view_abilities_hook = mode ? abilities : NULL;
        check_answer = mode >= 2;
        for (int p = 0; p < (int)N_ELEMENTS(prompts); ++p) {
            debug_step = 0;
            checks = quantities = dirs = debug_calls = flushes = ability_calls = 0;
            check_prompt = quantity_prompt = "<uncalled>";
            quantity_max = ability_count = -999;
            bool answer = get_check(prompts[p]);
            printf("%d\t%d\t%d,%d,%s\t", mode, p, answer, checks, optional(check_prompt));
            int maximum = p - 1;
            int qty = get_quantity(prompts[p], maximum);
            printf("%d,%d,%d,%s\t", qty, quantities, quantity_max, optional(quantity_prompt));
            int dir = 4;
            bool aimed = get_aim_dir(p == 0 ? NULL : &dir);
            printf("%d,%d,%d\t", aimed, dirs, dir);
            checks = 0;
            check_prompt = "<uncalled>";
            debug_step = 0;
            messages_init();
            event_add_handler(EVENT_MESSAGE, observed_message, NULL);
            event_add_handler(EVENT_MESSAGE_FLUSH, observed_flush, NULL);
            bool confirmed = confirm_debug();
            event_remove_handler(EVENT_MESSAGE_FLUSH, observed_flush, NULL);
            event_remove_handler(EVENT_MESSAGE, observed_message, NULL);
            debug_order[debug_step] = 0;
            printf("%d,%d,%d,%d,%s,%u,%s", confirmed, debug_calls, checks, flushes,
                optional(check_prompt), (unsigned)messages_num(), debug_order);
            for (uint16_t message = 0; message < messages_num(); ++message)
                printf("|%s", message_str(message));
            putchar('\t');
            messages_free();
            struct player_ability list[3] = { {0} };
            view_ability_menu(p == 0 ? NULL : list, p == 0 ? 0 : p);
            printf("%d,%d\n", ability_calls, ability_count);
        }
    }
    return 0;
}
