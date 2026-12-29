#include "angband.h"
#include "ui-term.h"

static void print_terminal(int width, int height)
{
    term terminal = { 0 };
    if (term_init(&terminal, width, height, 8)) abort();
    Term = &terminal;
    int w, h;
    int result = Term_get_size(&w, &h);
    printf("size\t%d\t%d\t%d\n", result, w, h);

    const bool visibility[] = { false, true, true, false };
    for (size_t i = 0; i < N_ELEMENTS(visibility); ++i) {
        bool visible = !visibility[i];
        int change = Term_set_cursor(visibility[i]);
        int query = Term_get_cursor(&visible);
        printf("visibility\t%d\t%d\t%d\n", change, query, visible);
    }

    terminal.scr->cu = true;
    terminal.scr->cx = width - 1;
    terminal.scr->cy = height - 1;
    terminal.scr->a[0][0] = 9;
    terminal.scr->c[0][0] = L'z';
    terminal.scr->a[height - 1][width - 1] = 287;
    terminal.scr->c[height - 1][width - 1] = 0x03a9;
    const int positions[][2] = {
        { -1, 0 }, { 0, 0 }, { width - 1, height - 1 },
        { 0, -1 }, { width, 0 }, { 0, height }
    };
    for (size_t i = 0; i < N_ELEMENTS(positions); ++i) {
        int x = positions[i][0];
        int y = positions[i][1];
        int moved = Term_gotoxy(x, y);
        int cx, cy;
        int located = Term_locate(&cx, &cy);
        printf("position\t%d\t%d\t%d\t%d\t%d\t%d\n", x, y, moved, located, cx, cy);
        int attr = -7;
        wchar_t ch = L'?';
        int read = Term_what(x, y, &attr, &ch);
        printf("cell\t%d\t%d\t%d\t%d\t%d\n", x, y, read, attr, (int)ch);
    }
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    int w, h;
    int result = Term_get_size(&w, &h);
    printf("size\t%d\t%d\t%d\n", result, w, h);
    print_terminal(3, 2);
    print_terminal(1, 1);
    print_terminal(81, 25);
    return 0;
}
