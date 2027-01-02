#include "angband.h"
#include "ui-term.h"

static errr hook_a(int operation, int value)
{
    return operation - 2 * value;
}

static errr hook_b(int operation, int value)
{
    return 3 * operation + value;
}

int main(void)
{
    term windows[3] = { { .xtra_hook = hook_a }, { 0 }, { .xtra_hook = hook_b } };
    puts("window\toperation\tvalue\tresult");
    const int operations[][2] = { { 1, 0 }, { 2, 1 }, { 4, -3 }, { 5, 37 }, { 0, 0 } };
    for (size_t i = 0; i < N_ELEMENTS(operations); ++i) {
        for (size_t window = 0; window < N_ELEMENTS(windows); ++window) {
            Term = &windows[window];
            int operation = operations[i][0];
            int value = operations[i][1];
            printf("%zu\t%d\t%d\t%d\n", window, operation, value, Term_xtra(operation, value));
        }
    }
    Term = NULL;
    return 0;
}
