#include "angband.h"
#include "ui-term.h"
#include <locale.h>

static void run(int scenario, int width, int cursor, int limit, bool unusable, const char *input)
{
    term terminal = {0};
    int x, y, result, repeat = -9;

    term_init(&terminal, width, 2, 3);
    Term = &terminal;
    terminal.scr->cx = cursor;
    terminal.scr->cy = 1;
    terminal.scr->cu = unusable;
    terminal.y1 = 2;
    terminal.y2 = -1;
    for (y = 0; y < 2; ++y) {
        terminal.x1[y] = width;
        terminal.x2[y] = -1;
        for (x = 0; x < width; ++x) {
            terminal.scr->a[y][x] = 1;
            terminal.scr->c[y][x] = 'a' + x % 26;
            terminal.scr->ta[y][x] = 9;
            terminal.scr->tc[y][x] = 't';
        }
    }
    result = Term_addstr(limit, 5, input);
    if (scenario == 3) repeat = Term_addstr(-1, 3, "next");
    printf("C\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", scenario, result, repeat,
        terminal.scr->cx, terminal.scr->cy, terminal.scr->cu, terminal.y1, terminal.y2);
    for (y = 0; y < 2; ++y) {
        printf("B\t%d\t%d\t%d\n", y, terminal.x1[y], terminal.x2[y]);
        for (x = 0; x < width; ++x) {
            if (width <= 7 || x < 3 || x >= width - 4) {
                printf("S\t%d\t%d\t%d\t%d\t%d\t%d\n", y, x,
                    terminal.scr->a[y][x], (int) terminal.scr->c[y][x],
                    terminal.scr->ta[y][x], (int) terminal.scr->tc[y][x]);
            }
        }
    }
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    char bound[1026];
    if (!setlocale(LC_ALL, "C.UTF-8")) return 1;
    memset(bound, 'L', 1024);
    bound[1024] = (char)0xFF;
    bound[1025] = '\0';
    run(0, 7, 2, -1, false, "");
    run(1, 7, 2, 0, false, "ABC");
    run(2, 7, 1, 2, false, "AΩé");
    run(3, 7, 4, -1, false, "xyz");
    run(4, 7, 5, -1, false, "ABCDE");
    run(5, 7, 1, -1, true, "skip");
    run(6, 7, 2, 0, false, "A\xff");
    run(7, 1026, 0, -1, false, bound);
    run(8, 7, 3, -1, false, "🙂");
    return 0;
}
