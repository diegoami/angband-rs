#include "angband.h"
#include "ui-input.h"
#include "ui-term.h"

/* PINNED_SCAN_HELPER */

static int key_poll, polls, call_count;
static bool disconnect, on_bored;
static int operations[32], values[32];

static errr pump(int operation, int value)
{
    operations[call_count] = operation;
    values[call_count++] = value;
    if (operation == TERM_XTRA_BORED && on_bored) {
        Term_keypress('b', 0);
    }
    if (operation == TERM_XTRA_EVENT) {
        polls++;
        if (polls == key_poll) Term_keypress('e', 0);
        if (disconnect) terms_disconnecting = 1;
    }
    return 0;
}

static void sample(int cutoff, int arrival, bool buffered, bool bored, bool disconnect_on_poll,
    bool disconnected)
{
    term terminal = {0};
    term_init(&terminal, 8, 2, 16);
    terminal.xtra_hook = pump;
    Term = &terminal;
    key_poll = arrival;
    polls = call_count = 0;
    on_bored = bored;
    disconnect = disconnect_on_poll;
    terms_disconnecting = disconnected;
    if (buffered) Term_keypress('q', 0);
    ui_event result = inkey_aux(cutoff);
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%u\t%d\t",
        cutoff, arrival, buffered, bored, disconnect_on_poll, disconnected,
        result.type, result.type == EVT_KBRD ? result.key.code : 0,
        terminal.key_head, terminal.key_tail, terms_disconnecting);
    if (!call_count) putchar('-');
    for (int i = 0; i < call_count; ++i) {
        printf("%s%d:%d", i ? "," : "", operations[i], values[i]);
    }
    putchar('\n');
    term_nuke(&terminal);
    Term = NULL;
}

int main(void)
{
    puts("cutoff\tarrival\tbuffered\tbored\tdisconnect_on_poll\tdisconnected\ttype\tkey\thead\ttail\tfinal_disconnect\thooks");
    sample(-1, 0, true, false, false, false);
    sample(-1, 0, false, false, false, false);
    sample(1, 0, false, false, false, false);
    sample(3, 0, false, false, false, false);
    sample(3, 2, false, false, false, false);
    sample(3, 3, false, false, false, false);
    sample(0, 2, false, false, false, false);
    sample(0, 0, false, false, true, false);
    sample(2, 0, false, false, false, true);
    sample(0, 0, true, false, false, true);
    sample(3, 0, false, true, false, false);
    return 0;
}
