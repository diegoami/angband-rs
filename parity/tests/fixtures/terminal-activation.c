#include "angband.h"
#include "ui-term.h"

static char calls[128];
static size_t used;

static void append_call(char window, int op, int value)
{
    int written = snprintf(calls + used, sizeof(calls) - used, "%c%d,%d;", window, op, value);
    if (written < 0 || (size_t)written >= sizeof(calls) - used) exit(2);
    used += (size_t)written;
}

static void init_a(term *window)
{
    append_call('A', -1, window->active_flag);
    window->user_flag = true;
}

static void init_b(term *window)
{
    append_call('B', -1, window->active_flag);
    window->user_flag = true;
}

static errr hook_a(int op, int value)
{
    append_call('A', op, value);
    return 0;
}

static errr hook_b(int op, int value)
{
    append_call('B', op, value);
    return -7;
}

int main(void)
{
    term a = { 0 };
    term b = { 0 };
    if (term_init(&a, 8, 4, 3) || term_init(&b, 8, 4, 3)) return 1;
    a.init_hook = init_a;
    a.xtra_hook = hook_a;
    b.init_hook = init_b;
    b.xtra_hook = hook_b;
    term *steps[] = { NULL, &a, &a, &b, &a, NULL, NULL, &b };
    puts("step\tstatus\tactive\ta_flags\tb_flags\tcalls");
    for (size_t i = 0; i < N_ELEMENTS(steps); ++i) {
        used = 0;
        calls[0] = 0;
        errr status = Term_activate(steps[i]);
        int selected = Term == &a ? 1 : (Term == &b ? 2 : 0);
        printf("%zu\t%d\t%d\t%d%d%d\t%d%d%d\t%s\n", i, status, selected, a.active_flag,
            a.mapped_flag, a.user_flag, b.active_flag, b.mapped_flag, b.user_flag, *calls ? calls : "-");
    }
    Term = NULL;
    term_nuke(&a);
    term_nuke(&b);
    return 0;
}
