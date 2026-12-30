#include "angband.h"
#include "ui-term.h"

/* PINNED_MIXED_ROWS */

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

static errr text(int x, int y, int count, int attr, const wchar_t *characters)
{
    printf("T\t%d\t%d\t%d\t%d", x, y, count, attr);
    for (int i = 0; i < count; ++i) printf("\t%d", (int)characters[i]);
    putchar('\n');
    return -1;
}

static errr wipe(int x, int y, int count)
{
    printf("W\t%d\t%d\t%d\n", x, y, count);
    return -1;
}

static int double_height(int attr, wchar_t character)
{
    printf("H\t%d\t%d\n", attr, (int)character);
    if (attr < 140) return 0;
    return attr & 1 ? -1 : 1;
}

static void run(int scenario, int row, int first, int last, bool tall, bool always_text)
{
    term terminal = { 0 };
    int previous[WIDTH] = { 1, 1, 1, 0, 1, 1 };
    term_init(&terminal, WIDTH, HEIGHT, 3);
    Term = &terminal;
    terminal.pict_hook = picture;
    terminal.text_hook = text;
    terminal.wipe_hook = wipe;
    terminal.dblh_hook = double_height;
    terminal.always_text = always_text;
    tile_width = 2;
    tile_height = 2;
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
    case 1:
        screen->a[row][0] = screen->a[row][1] = 0;
        screen->a[row][2] = screen->a[row][3] = 3;
        screen->c[row][2] = 0x2605;
        screen->a[row][4] = 140;
        screen->a[row][5] = 255;
        break;
    case 2:
        screen->a[row][0] = 3;
        old->a[row][1] = screen->a[row][1] = 140;
        old->a[row + 1][2] = screen->a[row + 1][2] = 255;
        screen->ta[row + 1][2] = 142;
        old->a[row][4] = screen->a[row][4] = 255;
        break;
    case 3:
        old->a[row][1] = screen->a[row][1] = 140;
        old->ta[row + 2][3] = 141;
        old->a[row + 1][4] = 145;
        screen->a[row][4] = screen->a[row][5] = 0;
        break;
    case 4:
        old->a[row][3] = screen->a[row][3] = 140;
        old->a[row][4] = screen->a[row][4] = 255;
        screen->c[row][4] = 0x2605;
        break;
    case 5:
        old->a[row][1] = screen->a[row][1] = 140;
        previous[1] = 0;
        old->ta[row][2] = screen->ta[row][2] = 141;
        screen->a[row][4] = screen->a[row][5] = 0;
        break;
    default:
        break;
    }

    printf("C\t%d\n", scenario);
    if (tall) Term_fresh_row_both_dblh(row, first, last, previous);
    else Term_fresh_row_both(row, first, last);
    for (int x = 0; x < WIDTH; ++x) {
        printf("O\t%d\t%d\t%d\t%d\t%d\t%d\n", x, tall ? previous[x] : -1,
            old->a[row][x], (int)old->c[row][x], old->ta[row][x], (int)old->tc[row][x]);
    }
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    run(0, 1, 0, 5, false, false);
    run(1, 1, 1, 4, false, true);
    run(2, 1, 0, 5, false, false);
    run(3, 1, 1, 5, true, false);
    run(4, 1, 0, 4, true, false);
    run(5, 3, 1, 5, true, true);
    run(6, 1, 4, 3, true, false);
    return 0;
}
