#include "angband.h"
#include "ui-term.h"

static int scenario, event_requests;
static int operations[32], values[32], nops;

static errr input(int operation, int value)
{
    operations[nops] = operation;
    values[nops++] = value;
    if (operation == TERM_XTRA_BORED && scenario == 7) Term_keypress('B', 0);
    if (operation == TERM_XTRA_EVENT) {
        ++event_requests;
        if (scenario == 2) Term_mousepress(3, 1, 1);
        if (scenario == 3 && event_requests == 2) Term_keypress('w', 0);
        if (scenario == 5 || scenario == 6) terms_disconnecting = 1;
    }
    return 0;
}

static void poll(int step, bool wait, bool take)
{
    ui_event event;
    nops = 0;
    memset(&event, 0xff, sizeof(event));
    int status = Term_inkey(&event, wait, take);
    printf("%d\t%d\t%d\t%u\t", scenario, step, status, event.type);
    if (event.type == EVT_KBRD) printf("%u,%u", event.key.code, event.key.mods);
    else if (event.type == EVT_MOUSE) printf("%u,%u,%u,%u", event.mouse.x, event.mouse.y, event.mouse.button, event.mouse.mods);
    else putchar('-');
    printf("\t%u\t%u\t%d\t", Term->key_head, Term->key_tail, terms_disconnecting);
    if (!nops) putchar('-');
    for (int i = 0; i < nops; ++i) printf("%s%d:%d", i ? "," : "", operations[i], values[i]);
    putchar('\t');
    if (!log_size) putchar('-');
    for (int i = 0; i < log_size; ++i) {
        int index = (log_i + KEYLOG_SIZE - log_size + i) % KEYLOG_SIZE;
        printf("%s%u:%u", i ? "," : "", keylog[index].code, keylog[index].mods);
    }
    putchar('\n');
}

static void run(void)
{
    term terminal = {0};
    event_requests = log_i = log_size = terms_disconnecting = 0;
    term_init(&terminal, 8, 2, 16);
    terminal.xtra_hook = input;
    terminal.never_bored = scenario == 8;
    Term = &terminal;
    switch (scenario) {
    case 0:
        Term_keypress('a', 0);
        poll(0, false, false);
        poll(1, false, true);
        poll(2, false, true);
        break;
    case 1:
    case 2:
    case 7:
        poll(0, false, true);
        break;
    case 3:
    case 5:
        poll(0, true, true);
        break;
    case 4:
        Term_keypress('d', 0);
        terms_disconnecting = 1;
        poll(0, true, true);
        poll(1, true, true);
        break;
    case 6:
        poll(0, false, true);
        poll(1, false, true);
        break;
    case 8: {
        ui_event zero = {0};
        zero.key.type = EVT_KBRD;
        Term_event_push(&zero);
        poll(0, false, true);
        break;
    }
    case 9:
        for (int step = 0; step < 18; ++step) {
            Term_keypress('a' + step, 0);
            poll(step, false, true);
        }
        break;
    }
    term_nuke(&terminal);
    Term = NULL;
}

int main(void)
{
    puts("case\tstep\tstatus\ttype\tvalue\thead\ttail\tdisconnect\thooks\trecent");
    for (scenario = 0; scenario < 10; ++scenario) run();
    return 0;
}
