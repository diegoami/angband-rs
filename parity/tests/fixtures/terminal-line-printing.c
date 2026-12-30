#include "angband.h"
#include "ui-output.h"
#include "ui-term.h"
#include <locale.h>

enum { WIDTH = 7, HEIGHT = 2 };

static void run(int scenario, int row, int column, int attr, const char *input)
{
    term terminal = { 0 };
    term_init(&terminal, WIDTH, HEIGHT, 3);
    Term = &terminal;
    terminal.scr->cx = 2;
    terminal.scr->cy = 1;
    terminal.scr->cu = scenario == 7;
    terminal.y1 = HEIGHT;
    terminal.y2 = -1;
    for (int y = 0; y < HEIGHT; ++y) {
        terminal.x1[y] = WIDTH;
        terminal.x2[y] = -1;
        for (int x = 0; x < WIDTH; ++x) {
            terminal.scr->a[y][x] = x % 2 == 0 ? 1 : 7;
            terminal.scr->c[y][x] = 'a' + x;
            terminal.scr->ta[y][x] = 9;
            terminal.scr->tc[y][x] = 't';
        }
        terminal.scr->a[y][3] = 1;
        terminal.scr->c[y][3] = ' ';
    }
    if (attr < 0) {
        prt(input, row, column);
    } else {
        c_prt(attr, input, row, column);
    }
    printf("C\t%d\t%d\t%d\t%d\t%d\t%d\n", scenario, terminal.scr->cx,
        terminal.scr->cy, terminal.scr->cu, terminal.y1, terminal.y2);
    for (int y = 0; y < HEIGHT; ++y) {
        printf("B\t%d\t%d\t%d", y, terminal.x1[y], terminal.x2[y]);
        for (int x = 0; x < WIDTH; ++x) {
            printf("\t%d,%d,%d,%d", terminal.scr->a[y][x], (int)terminal.scr->c[y][x],
                terminal.scr->ta[y][x], (int)terminal.scr->tc[y][x]);
        }
        putchar('\n');
    }
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    if (!setlocale(LC_ALL, "C.UTF-8")) return 1;
    run(0, 1, 2, 5, "AΩé");
    run(1, 0, 0, -1, "abc");
    run(2, 1, 5, 6, "ABCD");
    run(3, 0, 1, 2, "");
    run(4, 1, 1, -1, "A\xff");
    run(5, 0, -1, 8, "Z");
    run(6, HEIGHT, 3, -1, "Y");
    run(7, 0, WIDTH, 3, "skip");
    run(8, 1, 0, 0, " ");
    return 0;
}
