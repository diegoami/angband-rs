#include "angband.h"
#include "ui-event.h"
#include "ui-term.h"

static void report(const char *operation, errr status)
{
    printf("%d\t%s\t%d\t%u\t%u", Term->complex_input, operation, status, Term->key_head, Term->key_tail);
    for (size_t i = 0; i < Term->key_size; ++i) {
        const ui_event *event = &Term->key_queue[i];
        if (event->type == EVT_KBRD) {
            printf("\t%d,%u,%u", event->type, (unsigned)event->key.code, event->key.mods);
        } else if (event->type == EVT_MOUSE) {
            printf("\t%d,%u,%u,%u,%u", event->type, event->mouse.x, event->mouse.y,
                event->mouse.button, event->mouse.mods);
        } else {
            printf("\t%d", event->type);
        }
    }
    putchar('\n');
}

int main(void)
{
    puts("complex\toperation\tstatus\thead\ttail\tslot0\tslot1\tslot2\tslot3\tslot4");
    for (int complex = 0; complex <= 1; ++complex) {
        term window = { 0 };
        if (term_init(&window, 7, 4, 5)) return 1;
        Term = &window;
        window.complex_input = complex;
        report("zero", Term_keypress(0, 0x11));
        report("ascii", Term_keypress('A', 2));
        report("linefeed", Term_keypress(10, 3));
        report("return", Term_keypress(13, 4));
        report("backspace", Term_keypress(8, 5));
        report("tab-overflow", Term_keypress(9, 6));
        report("escape", Term_keypress(27, 7));
        report("mouse", Term_mousepress(-1, 511, (char)0xe3));
        report("front-raw", Term_key_push(13, 8));
        ui_event resize = { .type = EVT_RESIZE };
        report("front-resize", Term_event_push(&resize));
        report("front-null", Term_event_push(NULL));
        report("front-zero", Term_key_push(0, 9));
        report("front-overflow", Term_key_push('Z', 10));
        report("front-wrap", Term_key_push(0x10ffff, 11));
        report("mouse-again", Term_mousepress(3, 5, (char)0x62));
        term_nuke(&window);
    }
    Term = NULL;
    return 0;
}
