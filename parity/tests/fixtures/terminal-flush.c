#include "angband.h"
#include "ui-event.h"
#include "ui-term.h"

static int calls;
static int operation;
static int value;
static errr hook_status;

static errr observe_flush(int command, int detail)
{
    ++calls;
    operation = command;
    value = detail;
    return hook_status;
}

int main(void)
{
    puts("case\tstatus\tcalls\toperation\tvalue\thead\ttail\textra\tslots");
    for (int scenario = 0; scenario < 4; ++scenario) {
        term window = { 0 };
        if (term_init(&window, 7, 4, 4)) return 1;
        window.key_head = 3;
        window.key_tail = 1;
        window.key_xtra = 2;
        for (size_t i = 0; i < window.key_size; ++i) {
            window.key_queue[i].key = (struct keypress) {
                .type = EVT_KBRD, .code = (keycode_t)('A' + i), .mods = (uint8_t)i,
            };
        }
        calls = 0;
        operation = -1;
        value = -1;
        hook_status = (scenario == 2) ? -7 : 0;
        if (scenario != 3) window.xtra_hook = observe_flush;
        Term = scenario ? &window : NULL;
        errr status = Term_flush();
        printf("%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t", scenario, status, calls, operation, value,
            window.key_head, window.key_tail, window.key_xtra);
        for (size_t i = 0; i < window.key_size; ++i) putchar((int)window.key_queue[i].key.code);
        putchar('\n');
        term_nuke(&window);
    }
    Term = NULL;
    return 0;
}
