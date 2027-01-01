#include "angband.h"
#include "ui-term.h"

/* PINNED_DOUBLE_HEIGHT_ROW */

enum { WIDTH = 6, HEIGHT = 4 };

static errr picture(int x, int y, int count, const int *attrs,
    const wchar_t *characters, const int *terrain_attrs, const wchar_t *terrain_characters)
{
    printf("P\t%d\t%d\t%d", x, y, count);
    for (int i = 0; i < count; ++i) {
        printf("\t%d,%d,%d,%d", attrs[i], (int)characters[i], terrain_attrs[i], (int)terrain_characters[i]);
    }
    putchar('\n');
    return -1;
}

static int double_height(int attr, wchar_t character)
{
    printf("H\t%d\t%d\n", attr, (int)character);
    if (attr < 140) return 0;
    return attr & 1 ? -1 : 1;
}

static void run(int scenario, int row, int first, int last, int height)
{
    term terminal = { 0 };
    int previous[WIDTH] = { 1, 1, 1, 0, 1, 1 };
    term_init(&terminal, WIDTH, HEIGHT, 3);
    Term = &terminal;
    terminal.pict_hook = picture;
    terminal.dblh_hook = double_height;
    tile_height = height;
    term_win *old = terminal.old;
    term_win *screen = terminal.scr;
    for (int y = 0; y < HEIGHT; ++y) {
        for (int x = 0; x < WIDTH; ++x) {
            old->a[y][x] = screen->a[y][x] = 1;
            old->c[y][x] = screen->c[y][x] = 'A' + x;
            old->ta[y][x] = screen->ta[y][x] = 2;
            old->tc[y][x] = screen->tc[y][x] = 'a' + x;
        }
    }
    switch (scenario) {
    case 0:
        screen->a[row][1] = 3;
        screen->c[row][2] = 0x2605;
        screen->ta[row][4] = 131;
        break;
    case 1:
        old->a[row][1] = screen->a[row][1] = 140;
        old->ta[row][2] = screen->ta[row][2] = 141;
        old->a[row][3] = screen->a[row][3] = 142;
        break;
    case 2:
        old->ta[row + height][1] = 142;
        screen->a[row + height][2] = 144;
        old->a[row + height][3] = screen->a[row + height][3] = 143;
        screen->c[row + height][3] = 'z';
        old->a[row + 1][4] = 145;
        break;
    case 3:
        old->a[row][1] = screen->a[row][1] = 140;
        previous[1] = 0;
        old->ta[row][2] = screen->ta[row][2] = 141;
        screen->tc[row][5] = 'z';
        break;
    default:
        break;
    }

    printf("C\t%d\n", scenario);
    Term_fresh_row_pict_dblh(row, first, last, previous);
    for (int x = 0; x < WIDTH; ++x) {
        printf("O\t%d\t%d\t%d\t%d\t%d\t%d\n", x, previous[x],
            old->a[row][x], (int)old->c[row][x], old->ta[row][x], (int)old->tc[row][x]);
    }
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    run(0, 1, 1, 5, 1);
    run(1, 1, 1, 4, 1);
    run(2, 1, 1, 5, 2);
    run(3, 3, 1, 5, 2);
    run(4, 1, 4, 3, 1);
    return 0;
}
