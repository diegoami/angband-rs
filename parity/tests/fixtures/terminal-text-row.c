#include "angband.h"
#include "ui-term.h"

/* PINNED_TEXT_ROW */

static errr text(int x, int y, int count, int attr, const wchar_t *characters)
{
    int i;
    printf("T\t%d\t%d\t%d\t%d", x, y, count, attr);
    for (i = 0; i < count; ++i) printf("\t%d", (int) characters[i]);
    putchar('\n');
    return -1;
}

static errr wipe(int x, int y, int count)
{
    printf("W\t%d\t%d\t%d\n", x, y, count);
    return -1;
}

static void run(int id, bool always_text, int start, int end)
{
    enum { WIDTH = 8 };
    int current_a[WIDTH] = { 0, 0, 1, 1, 2, 2, 2, 3 };
    wchar_t current_c[WIDTH] = { 'u', 'v', 'x', 'k', 'w', 0x2605, 'r', 'z' };
    int old_a[WIDTH] = { 1, 1, 1, 1, 1, 1, 1, 1 };
    wchar_t old_c[WIDTH] = { 'x', 'x', 'x', 'x', 'x', 'x', 'x', 'x' };
    int old_ta[WIDTH] = { 7, 7, 7, 7, 7, 7, 7, 7 };
    wchar_t old_tc[WIDTH] = { 't', 't', 't', 't', 't', 't', 't', 't' };
    int *old_a_rows[] = { NULL, old_a };
    wchar_t *old_c_rows[] = { NULL, old_c };
    int *old_ta_rows[] = { NULL, old_ta };
    wchar_t *old_tc_rows[] = { NULL, old_tc };
    int *current_a_rows[] = { NULL, current_a };
    wchar_t *current_c_rows[] = { NULL, current_c };
    term_win old = { .a = old_a_rows, .c = old_c_rows, .ta = old_ta_rows, .tc = old_tc_rows };
    term_win screen = { .a = current_a_rows, .c = current_c_rows };
    term terminal = { .old = &old, .scr = &screen, .always_text = always_text,
        .text_hook = text, .wipe_hook = wipe };
    int x;

    if (id == 3) {
        old_a[5] = current_a[5];
        old_c[5] = current_c[5];
    }
    if (id == 4) {
        memcpy(old_a, current_a, sizeof(old_a));
        memcpy(old_c, current_c, sizeof(old_c));
    }
    Term = &terminal;
    printf("C\t%d\n", id);
    Term_fresh_row_text(1, start, end);
    for (x = 0; x < WIDTH; ++x) {
        printf("O\t%d\t%d\t%d\t%d\t%d\n", x, old_a[x], (int) old_c[x], old_ta[x], (int) old_tc[x]);
    }
    Term = NULL;
}

int main(void)
{
    run(0, false, 0, 7);
    run(1, true, 0, 7);
    run(2, false, 1, 5);
    run(3, false, 0, 7);
    run(4, false, 0, 7);
    run(5, false, 6, 5);
    return 0;
}
