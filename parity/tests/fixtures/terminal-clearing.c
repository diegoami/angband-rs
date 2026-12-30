#include "angband.h"
#include "ui-term.h"

static void run_case(bool clear, int x, int y, int count)
{
    const int width = 4;
    const int height = 2;
    term terminal = { 0 };
    if (term_init(&terminal, width, height, 8)) abort();
    Term = &terminal;
    terminal.old->a[0][0] = 42;
    terminal.total_erase = false;
    terminal.y1 = height;
    terminal.y2 = -1;
    terminal.scr->cu = true;
    terminal.scr->cv = true;
    terminal.scr->cx = 2;
    terminal.scr->cy = 1;
    terminal.scr->cnx = 3;
    terminal.scr->cny = 4;
    for (int row = 0; row < height; ++row) {
        terminal.x1[row] = width;
        terminal.x2[row] = -1;
        for (int col = 0; col < width; ++col) {
            terminal.scr->a[row][col] = col == 1 ? COLOUR_WHITE : 4 + col + row;
            terminal.scr->c[row][col] = col == 1 ? L' ' : L'A' + col + width * row;
            terminal.scr->ta[row][col] = 10 + col + row;
            terminal.scr->tc[row][col] = L'a' + col + width * row;
        }
    }
    int result = clear ? Term_clear() : Term_erase(x, y, count);
    printf("%d\t%d\t%d\t%d\t%d", clear, x, y, count, result);
    printf("\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d", terminal.scr->cx, terminal.scr->cy,
        terminal.scr->cu, terminal.scr->cv, terminal.scr->cnx, terminal.scr->cny, terminal.y1,
        terminal.y2, terminal.total_erase, terminal.old->a[0][0]);
    for (int row = 0; row < height; ++row) {
        printf("\t%d\t%d", terminal.x1[row], terminal.x2[row]);
        for (int col = 0; col < width; ++col) {
            printf("\t%d\t%d\t%d\t%d", terminal.scr->a[row][col], (int)terminal.scr->c[row][col],
                terminal.scr->ta[row][col], (int)terminal.scr->tc[row][col]);
        }
    }
    putchar('\n');
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    puts("clear\tx\ty\tcount\tresult\tcursor_and_screen");
    run_case(false, 1, 0, 1);
    run_case(false, 0, 0, 3);
    run_case(false, 2, 1, 9);
    run_case(false, -1, 0, 2);
    run_case(false, 4, 0, 2);
    run_case(false, 0, 2, 2);
    run_case(false, 0, 0, 0);
    run_case(false, 0, 0, -2);
    run_case(false, 2, 0, 2);
    run_case(true, 0, 0, 0);
    return 0;
}
