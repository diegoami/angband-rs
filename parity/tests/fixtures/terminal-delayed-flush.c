#include "angband.h"
#include "game-event.h"
#include "ui-event.h"
#include "ui-term.h"

static bool inkey_xtra;
static uint32_t inkey_scan;
static bool inkey_flag;
static struct keypress *inkey_next;

/* PINNED_FLUSH */

static void record(const char *scenario)
{
    printf("%s %u %u %u %u %u %u %u\n", scenario, (unsigned)inkey_xtra,
        (unsigned)inkey_scan, (unsigned)inkey_flag,
        inkey_next ? (unsigned)inkey_next->code : 0,
        (unsigned)Term->key_head, (unsigned)Term->key_tail,
        Term->key_head != Term->key_tail ? (unsigned)Term->key_queue[Term->key_tail].key.code : 0);
}

int main(void)
{
    term terminal = { 0 };
    struct keypress pending = { .type = EVT_KBRD, .code = 'm' };
    term_init(&terminal, 8, 2, 16);
    Term_activate(&terminal);
    Term_keypress('q', 0);
    inkey_next = &pending;
    inkey_scan = 19;
    inkey_flag = true;
    event_add_handler(EVENT_INPUT_FLUSH, probe_flush, NULL);

    record("before");
    event_signal(EVENT_INPUT_FLUSH);
    record("requested");
    event_signal(EVENT_INPUT_FLUSH);
    record("repeated");

    inkey_next = NULL;
    inkey_xtra = false;
    inkey_scan = 0;
    inkey_flag = false;
    Term->key_tail = Term->key_head;
    event_signal(EVENT_INPUT_FLUSH);
    record("empty");
    event_remove_handler(EVENT_INPUT_FLUSH, probe_flush, NULL);
    Term_activate(NULL);
    term_nuke(&terminal);
    return 0;
}
