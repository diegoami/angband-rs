#include "angband.h"
#include "ui-term.h"

enum { WIDTH = 5, HEIGHT = 3 };

int main(void)
{
    static const struct {
        int x, y, n, attr;
        const wchar_t *text;
        int terrain, dirty;
    } cases[] = {
        { 0, 0, 4, 2, L"ABCD", 0, 0 },
        { 0, 0, 4, 2, L"AZCD", 0, 0 },
        { 1, 1, 3, 2, L"BCD", 1, 0 },
        { 1, 1, 4, 6, L"BCDE", 0, 1 },
        { 4, 2, 1, 2, L"Ω", 0, 0 },
        { 0, 2, 0, 3, L"", 0, 0 },
        { 0, 0, 5, 2, L"AXCYE", 0, 0 },
    };
    puts("case\ty1\ty2\tcx\tcy\tcu\tcv\trow0\trow1\trow2");
    for (size_t scenario = 0; scenario < N_ELEMENTS(cases); ++scenario) {
        term window = { 0 };
        if (term_init(&window, WIDTH, HEIGHT, 3)) return 1;
        Term = &window;
        term_win *screen = window.scr;
        screen->cx = 1;
        screen->cy = 2;
        screen->cu = true;
        screen->cv = false;
        window.y1 = HEIGHT;
        window.y2 = -1;
        for (int y = 0; y < HEIGHT; ++y) {
            window.x1[y] = WIDTH;
            window.x2[y] = -1;
            for (int x = 0; x < WIDTH; ++x) {
                screen->a[y][x] = 2;
                screen->c[y][x] = L'A' + x;
                screen->ta[y][x] = 0;
                screen->tc[y][x] = 0;
            }
        }
        if (cases[scenario].terrain) {
            screen->ta[1][2] = 8;
            screen->tc[1][2] = L't';
        }
        if (cases[scenario].dirty) {
            window.y1 = window.y2 = 2;
            window.x1[2] = window.x2[2] = 4;
        }

        Term_queue_chars(cases[scenario].x, cases[scenario].y, cases[scenario].n,
            cases[scenario].attr, cases[scenario].text);

        printf("%zu\t%d\t%d\t%d\t%d\t%d\t%d", scenario,
            window.y1, window.y2, screen->cx, screen->cy, screen->cu, screen->cv);
        for (int y = 0; y < HEIGHT; ++y) {
            printf("\t%d,%d", window.x1[y], window.x2[y]);
            for (int x = 0; x < WIDTH; ++x) {
                printf(";%d,%d,%d,%d", screen->a[y][x], (int)screen->c[y][x],
                    screen->ta[y][x], (int)screen->tc[y][x]);
            }
        }
        putchar('\n');
        term_nuke(&window);
    }
    Term = NULL;
    return 0;
}
