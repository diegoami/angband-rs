#include "angband.h"
#include "game-event.h"
#include "game-world.h"
#include "ui-input.h"
#include "ui-term.h"
#include <locale.h>

static uint32_t reply;
static bool sent;

static void show_row(const char *label)
{
    printf("%s\t%d\t%d\t%d", label, Term->scr->cx, Term->scr->cy, Term->scr->cu);
    for (int x = 0; x < Term->wid; ++x) {
        printf("\t%d,%d", Term->scr->a[0][x], (int)Term->scr->c[0][x]);
    }
    putchar('\n');
}

static void record_message_flush(game_event_type event, game_event_data *data, void *user)
{
    printf("M\n");
}

static errr frontend(int operation, int value)
{
    if (operation == TERM_XTRA_EVENT && !sent) {
        ui_event event = { .key = { EVT_KBRD, reply, 0 } };
        show_row("P");
        Term_event_push(&event);
        sent = true;
    }
    return 0;
}

static void run(int scenario, int width, const char *prompt, const char *options,
    size_t length, char fallback, uint32_t key)
{
    static struct player fixture_player;
    term terminal = { 0 };
    player = &fixture_player;
    term_init(&terminal, width, 2, 8);
    terminal.active_flag = true;
    terminal.mapped_flag = true;
    terminal.never_bored = true;
    terminal.total_erase = false;
    terminal.xtra_clear = false;
    terminal.y1 = 2;
    terminal.y2 = 0;
    terminal.xtra_hook = frontend;
    term_screen = &terminal;
    Term = &terminal;
    for (int x = 0; x < width; ++x) {
        terminal.scr->a[0][x] = 3;
        terminal.scr->c[0][x] = '*';
    }
    reply = key;
    sent = false;
    event_add_handler(EVENT_MESSAGE_FLUSH, record_message_flush, NULL);
    printf("C\t%d\n", scenario);
    char answer = get_char(prompt, options, length, fallback);
    printf("R\t%d\n", (int)answer);
    show_row("E");
    event_remove_handler(EVENT_MESSAGE_FLUSH, record_message_flush, NULL);
    Term = NULL;
    term_screen = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    if (!setlocale(LC_ALL, "C.UTF-8")) return 1;
    char ascii[90];
    char utf8[82];
    memset(ascii, 'x', sizeof(ascii) - 1);
    ascii[sizeof(ascii) - 1] = '\0';
    utf8[0] = 'x';
    for (int i = 1; i < (int)sizeof(utf8) - 1; i += 2) {
        utf8[i] = (char)0xc3;
        utf8[i + 1] = (char)0xa9;
    }
    utf8[sizeof(utf8) - 1] = '\0';
    run(0, 22, "Study? ", "yns", 3, 'n', 'Y');
    run(1, 22, "Study? ", "yns", 3, 'n', 'q');
    run(2, 22, "Study? ", "yns", 3, 'n', ESCAPE);
    run(3, 18, "Choose ", "A", 1, '?', 'A');
    run(4, 18, "Empty ", "", 0, (char)0xe9, 'x');
    run(5, 17, "Pick ", "ab", 0, 'a', 'b');
    run(6, 82, ascii, "abcdefghijklmnop", 16, 'a', 'p');
    run(7, 18, "Réessayer? ", "ab", 2, 'b', 0x161);
    run(8, 82, utf8, "ab", 2, 'b', 'a');
    run(9, 17, "Unicode ", "B", 1, 'a', 0x142);
    run(10, 11, "Full sentence ", " ", 1, '?', ' ');
    return 0;
}
