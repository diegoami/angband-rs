#include "angband.h"
#include "ui-term.h"

/* PINNED_PICTURE_ROW */

enum { WIDTH = 6, HEIGHT = 4 };

static errr picture(int x, int y, int count, const int *attrs,
    const wchar_t *characters, const int *terrain_attrs, const wchar_t *terrain_characters)
{
    int n;
    printf("P\t%d\t%d\t%d", x, y, count);
    for (n = 0; n < count; ++n) {
        printf("\t%d,%d,%d,%d", attrs[n], (int) characters[n], terrain_attrs[n], (int) terrain_characters[n]);
    }
    putchar('\n');
    return -1;
}

static void run(int scenario, int start, int end)
{
    term terminal = {0};
    int x, y;

    term_init(&terminal, WIDTH, HEIGHT, 3);
    Term = &terminal;
    terminal.pict_hook = picture;
    for (y = 0; y < HEIGHT; ++y) {
        for (x = 0; x < WIDTH; ++x) {
            terminal.old->a[y][x] = terminal.scr->a[y][x] = 1;
            terminal.old->c[y][x] = terminal.scr->c[y][x] = 'A' + x;
            terminal.old->ta[y][x] = terminal.scr->ta[y][x] = 2;
            terminal.old->tc[y][x] = terminal.scr->tc[y][x] = 'a' + x;
        }
    }
    if (scenario != 2) {
        terminal.scr->a[2][0] = 3;
        terminal.scr->c[2][1] = 0x2605;
        terminal.scr->ta[2][3] = 129;
        terminal.scr->tc[2][4] = 'z';
        terminal.scr->a[2][5] = 255;
    }
    printf("C\t%d\n", scenario);
    Term_fresh_row_pict(2, start, end);
    for (x = 0; x < WIDTH; ++x) {
        printf("O\t%d\t%d\t%d\t%d\t%d\n", x, terminal.old->a[2][x],
            (int) terminal.old->c[2][x], terminal.old->ta[2][x], (int) terminal.old->tc[2][x]);
    }
    Term = NULL;
    term_nuke(&terminal);
}

static void padding(int scenario, int anchor_y, int anchor_x, int change_y, int change_x,
    int field, bool wanted_padding, int w, int h)
{
    term terminal = {0};
    int original = (field == 0) ? 254 : 255;
    int expected = wanted_padding ? 255 : 1;

    term_init(&terminal, WIDTH, HEIGHT, 3);
    terminal.old->a[change_y][change_x] = original;
    terminal.scr->a[change_y][change_x] = expected;
    if (field == 1) terminal.scr->c[change_y][change_x] = 41;
    if (field == 2) terminal.scr->ta[change_y][change_x] = 42;
    if (field == 3) terminal.scr->tc[change_y][change_x] = 43;
    tile_width = w;
    tile_height = h;
    printf("D\t%d\t%d\n", scenario, is_padding_changed(&terminal, anchor_y, anchor_x));
    term_nuke(&terminal);
}

int main(void)
{
    run(0, 0, 5);
    run(1, 1, 4);
    run(2, 0, 5);
    run(3, 5, 4);
    padding(0, 0, 1, 0, 2, 0, true, 2, 1);
    padding(1, 0, 1, 1, 1, 1, true, 1, 2);
    padding(2, 1, 2, 2, 3, 2, true, 2, 2);
    padding(3, 0, 2, 0, 3, 3, true, 2, 3);
    padding(4, 0, 1, 0, 1, 0, true, 3, 2);
    padding(5, 0, 1, 1, 1, 2, false, 1, 2);
    padding(6, 3, 4, 3, 5, 1, true, 4, 4);
    padding(7, 3, 5, 3, 5, 1, true, 4, 4);
    padding(8, 0, 0, 2, 0, 0, true, 2, 2);
    padding(9, 0, 0, 1, 0, 4, true, 2, 2);
    padding(10, 0, 0, 0, 1, 0, true, 2, 0);
    return 0;
}
