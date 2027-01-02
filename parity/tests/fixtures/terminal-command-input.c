#include "angband.h"
#include "game-world.h"
#include "savefile.h"
#include "ui-input.h"
#include "ui-output.h"
#include "ui-term.h"

static int events;
static int arrival;

static errr frontend(int operation, int value)
{
    printf("X\t%d\t%d\t%d\n", Term == term_screen ? 0 : 1, operation, value);
    if (operation == TERM_XTRA_EVENT && ++events == arrival) Term_keypress('e', 0);
    return 0;
}

static void print_state(const term *former, ui_event event)
{
    int code = 0, mods = 0, x = 0, y = 0, button = 0;
    if (event.type == EVT_MOUSE) {
        mods = event.mouse.mods;
        x = event.mouse.x;
        y = event.mouse.y;
        button = event.mouse.button;
    } else if (event.type == EVT_KBRD || event.type == EVT_BUTTON) {
        code = event.key.code;
        mods = event.key.mods;
    }
    printf("R\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%d\t%d\t%d\t%d\t%d\t%d\n",
        event.type, code, mods, x, y, button, Term == term_screen ? 0 : 1,
        former->scr->cv, former->old->cv, term_screen->scr->cv, term_screen->old->cv,
        character_saved, inkey_scan, inkey_flag, inkey_next && inkey_next->code,
        former->key_head, former->key_tail, term_screen->key_head, term_screen->key_tail);
}

static void run(int scenario)
{
    static struct player fixture_player;
    term windows[2] = { { 0 }, { 0 } };
    struct keypress macro[] = {
        { EVT_KBRD, '(', 0 }, { EVT_KBRD, 'A', 1 }, { EVT_KBRD, ')', 0 },
        { EVT_KBRD, 'B', 2 }, { EVT_NONE, 0, 0 },
    };
    struct keypress literal[] = { { EVT_KBRD, '`', 0 }, { EVT_NONE, 0, 0 } };
    struct keypress marker[] = { { EVT_KBRD, '(', 0 }, { EVT_NONE, 0, 0 } };
    player = &fixture_player;
    for (int i = 0; i < 2; ++i) {
        term_init(&windows[i], 8, 2, 8);
        windows[i].mapped_flag = true;
        windows[i].active_flag = true;
        windows[i].total_erase = false;
        windows[i].xtra_clear = false;
        windows[i].never_bored = true;
        windows[i].y1 = 2;
        windows[i].y2 = 0;
        windows[i].xtra_hook = frontend;
        angband_term[i] = &windows[i];
    }
    events = 0;
    arrival = 0;
    inkey_next = NULL;
    inkey_scan = SCAN_OFF;
    inkey_flag = false;
    screen_save_depth = 0;
    character_saved = true;
    Term = term_screen;
    switch (scenario) {
    case 0:
        inkey_next = macro;
        inkey_scan = 3;
        inkey_flag = true;
        break;
    case 1:
        inkey_next = literal;
        break;
    case 2:
        Term_keypress('`', KC_MOD_ALT);
        break;
    case 3:
        inkey_scan = SCAN_INSTANT;
        break;
    case 4:
        inkey_scan = 3;
        windows[1].total_erase = true;
        windows[1].xtra_clear = true;
        break;
    case 5:
        arrival = 2;
        break;
    case 6:
        inkey_next = macro;
        arrival = 2;
        flush(EVENT_INPUT_FLUSH, NULL, NULL);
        Term = &windows[1];
        Term_keypress('s', 0);
        break;
    case 7:
        arrival = 2;
        inkey_flag = true;
        break;
    case 8:
        arrival = 2;
        inkey_flag = true;
        screen_save_depth = 1;
        break;
    case 9:
    case 10: {
        ui_event mouse = { .mouse = { EVT_MOUSE, 4, 1, scenario == 9 ? 1 : 2, 0 } };
        Term_event_push(&mouse);
        break;
    }
    case 11: {
        ui_event button = { .key = { EVT_BUTTON, 'W', KC_MOD_SHIFT } };
        Term_event_push(&button);
        break;
    }
    case 12:
    case 13: {
        ui_event other = { .type = scenario == 12 ? EVT_DISCONNECT : EVT_ESCAPE };
        Term_event_push(&other);
        break;
    }
    case 14: {
        ui_event resize = { .type = EVT_RESIZE };
        Term_keypress('k', 0);
        Term_event_push(&resize);
        break;
    }
    case 15:
        Term_keypress('i', 0);
        inkey_scan = SCAN_INSTANT;
        windows[1].scr->cv = true;
        break;
    case 16:
        inkey_next = marker;
        Term_keypress('m', 0);
        break;
    case 17:
        inkey_scan = 5;
        arrival = 4;
        break;
    case 18:
        Term_keypress('a', 0);
        break;
    case 19:
        Term_keypress('v', 0);
        player->opts.opt[OPT_show_target] = true;
        inkey_flag = true;
        break;
    default:
        break;
    }
    term *former = scenario == 18 ? &windows[0] : &windows[1];
    Term = former;
    printf("C\t%d\n", scenario);
    if (scenario >= 9 && scenario <= 14) {
        ui_event event = { .key = inkey() };
        print_state(former, event);
    } else {
        print_state(former, inkey_ex());
        if (scenario == 0) print_state(former, inkey_ex());
    }
    inkey_next = NULL;
    player->opts.opt[OPT_show_target] = false;
    Term = NULL;
    for (int i = 0; i < 2; ++i) {
        angband_term[i] = NULL;
        term_nuke(&windows[i]);
    }
}

int main(void)
{
    for (int scenario = 0; scenario < 20; ++scenario) run(scenario);
    return 0;
}
