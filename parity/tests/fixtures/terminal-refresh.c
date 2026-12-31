#include "angband.h"
#include "ui-term.h"

enum { WIDTH = 5, HEIGHT = 5 };

static errr extra(int operation, int value)
{
    printf("X\t%d\t%d\n", operation, value);
    return -1;
}

static errr cursor(int x, int y)
{
    printf("C\t%d\t%d\n", x, y);
    return -1;
}

static errr large_cursor(int x, int y)
{
    printf("B\t%d\t%d\n", x, y);
    return -1;
}

static errr wipe(int x, int y, int count)
{
    printf("W\t%d\t%d\t%d\n", x, y, count);
    return -1;
}

static errr text(int x, int y, int count, int attr, const wchar_t *characters)
{
    printf("T\t%d\t%d\t%d\t%d", x, y, count, attr);
    for (int i = 0; i < count; ++i) printf("\t%d", (int)characters[i]);
    putchar('\n');
    return -1;
}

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
    return attr >= 140 ? (attr & 1 ? -1 : 1) : 0;
}

static void show_screen(const term_win *screen)
{
    printf("S\t%d\t%d\t%d\t%d\t%d\t%d\n",
        screen->cu, screen->cv, screen->cx, screen->cy, screen->cnx, screen->cny);
    for (int y = 0; y < HEIGHT; ++y) {
        printf("A\t%d", y);
        for (int x = 0; x < WIDTH; ++x) {
            printf("\t%d,%d,%d,%d", screen->a[y][x], (int)screen->c[y][x],
                screen->ta[y][x], (int)screen->tc[y][x]);
        }
        putchar('\n');
    }
}

static void run(int scenario)
{
    term terminal = { 0 };
    term_init(&terminal, WIDTH, HEIGHT, 3);
    Term = &terminal;
    terminal.mapped_flag = scenario != 0;
    terminal.total_erase = scenario == 0 || scenario == 2;
    terminal.xtra_clear = scenario <= 2 || scenario == 11;
    terminal.xtra_hook = extra;
    if (scenario < 13) {
        terminal.curs_hook = cursor;
        terminal.bigcurs_hook = scenario == 9 ? NULL : large_cursor;
        terminal.wipe_hook = wipe;
        terminal.text_hook = text;
        terminal.pict_hook = picture;
    }
    terminal.y1 = HEIGHT;
    terminal.y2 = 0;
    tile_width = 2;
    tile_height = 2;
    smlcurs = scenario == 9;
    bigcurs = scenario == 9;
    term_win *old = terminal.old;
    term_win *screen = terminal.scr;
    old->cnx = old->cny = screen->cnx = screen->cny = 1;
    for (int y = 0; y < HEIGHT; ++y) {
        terminal.x1[y] = WIDTH;
        terminal.x2[y] = 0;
        for (int x = 0; x < WIDTH; ++x) {
            old->a[y][x] = screen->a[y][x] = 1;
            old->c[y][x] = screen->c[y][x] = ' ';
            old->ta[y][x] = screen->ta[y][x] = 1;
            old->tc[y][x] = screen->tc[y][x] = ' ';
        }
    }
    if (scenario == 2) {
        terminal.icky_corner = true;
        old->a[0][0] = old->ta[0][0] = 145;
        old->c[1][2] = old->tc[1][2] = 'o';
        old->cv = true;
        screen->a[0][0] = 0;
        screen->a[0][1] = 2;
        screen->c[0][1] = 0x2605;
        screen->c[4][3] = 'Y';
        screen->c[4][4] = 'Z';
        screen->cv = true;
        screen->cx = 1;
    } else if (scenario >= 3 && scenario <= 7) {
        terminal.always_pict = scenario == 3 || scenario == 6;
        terminal.higher_pict = scenario != 7;
        terminal.always_text = scenario == 7;
        terminal.never_frosh = scenario == 4;
        terminal.dblh_hook = scenario >= 5 ? double_height : NULL;
        terminal.y1 = 0;
        terminal.y2 = 4;
        for (int y = 0; y < HEIGHT; ++y) {
            if (y != 1) {
                terminal.x1[y] = 0;
                terminal.x2[y] = WIDTH - 1;
            }
            old->a[y][1] = screen->a[y][1] = 140;
            old->ta[y][2] = screen->ta[y][2] = 141;
        }
        screen->a[0][0] = 0;
        screen->c[0][0] = 'a';
        screen->c[0][1] = 'b';
        screen->ta[0][2] = 144;
        screen->c[2][4] = 'c';
        screen->c[3][0] = 'd';
        screen->c[4][0] = 'e';
        screen->cv = true;
        screen->cx = 3;
        screen->cy = 2;
    } else if (scenario >= 8 && scenario <= 12) {
        terminal.soft_cursor = scenario != 11;
        terminal.saved = scenario == 9 || scenario == 10;
        old->cv = true;
        old->cx = 3;
        old->cy = 4;
        old->cnx = old->cny = 3;
        screen->cv = scenario != 12;
        screen->cu = scenario == 11;
        screen->cx = 1;
        screen->cy = 2;
    } else if (scenario >= 13) {
        terminal.soft_cursor = scenario == 13;
        terminal.higher_pict = scenario == 13;
        terminal.x1[0] = 0;
        terminal.x2[0] = 1;
        terminal.y1 = terminal.y2 = 0;
        screen->a[0][0] = 0;
        screen->a[0][1] = 145;
        screen->c[0][0] = 'n';
        screen->c[0][1] = 0x2605;
        screen->cv = scenario == 13;
    }

    printf("case\t%d\n", scenario);
    errr result = Term_fresh();
    printf("R\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", result,
        terminal.total_erase, terminal.xtra_clear, terminal.y1, terminal.y2,
        terminal.curs_hook != NULL, terminal.bigcurs_hook != NULL, terminal.wipe_hook != NULL,
        terminal.text_hook != NULL, terminal.pict_hook != NULL);
    printf("D");
    for (int y = 0; y < HEIGHT; ++y) printf("\t%d,%d", terminal.x1[y], terminal.x2[y]);
    putchar('\n');
    show_screen(old);
    if (scenario >= 13) {
        printf("F\t%d\t%d\t%d\t%d\t%d\n", terminal.curs_hook(0, 0),
            terminal.bigcurs_hook(1, 0), terminal.wipe_hook(0, 0, 0),
            terminal.text_hook(0, 0, 0, 0, NULL), terminal.pict_hook(0, 0, 0, NULL, NULL, NULL, NULL));
    }
    Term = NULL;
    term_nuke(&terminal);
}

int main(void)
{
    for (int scenario = 0; scenario < 15; ++scenario) run(scenario);
    return 0;
}
