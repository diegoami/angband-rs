#include "angband.h"
#include "ui-term.h"

static int nuke_calls;

static void record_nuke(term *terminal)
{
    ++nuke_calls;
    if (!terminal->active_flag || !terminal->scr || !terminal->old) abort();
}

static bool empty_screen(const term_win *screen, int w, int h)
{
    if (screen->cu || screen->cv || screen->cx || screen->cy || screen->cnx || screen->cny)
        return false;
    for (int y = 0; y < h; ++y) {
        for (int x = 0; x < w; ++x) {
            if (screen->a[y][x] || screen->c[y][x] || screen->ta[y][x] || screen->tc[y][x])
                return false;
        }
    }
    return true;
}

static void run_case(int w, int h, int keys, bool active)
{
    term terminal = { 0 };
    if (term_init(&terminal, w, h, keys)) abort();
    Term = &terminal;
    int read_w, read_h;
    bool cursor = true;
    if (Term_get_size(&read_w, &read_h) || Term_get_cursor(&cursor)) abort();
    bool dirty = terminal.y1 == 0 && terminal.y2 == h - 1;
    bool queue_empty = terminal.key_head == 0 && terminal.key_tail == 0;
    for (int y = 0; y < h; ++y) {
        dirty = dirty && terminal.x1[y] == 0 && terminal.x2[y] == w - 1;
    }
    for (int i = 0; i < keys; ++i) {
        queue_empty = queue_empty && terminal.key_queue[i].type == EVT_NONE;
    }
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d", w, h, keys, active,
        read_w, read_h, terminal.key_size, cursor, dirty, queue_empty, terminal.total_erase,
        empty_screen(terminal.old, w, h), empty_screen(terminal.scr, w, h));
    nuke_calls = 0;
    terminal.active_flag = active;
    terminal.mapped_flag = active;
    terminal.nuke_hook = record_nuke;
    Term = NULL;
    int result = term_nuke(&terminal);
    printf("\t%d\t%d\t%d\t%d\n", result, nuke_calls, terminal.active_flag, terminal.mapped_flag);
}

int main(void)
{
    puts("width\theight\tkeys\tactive\tread_width\tread_height\tkey_size\tcursor\tdirty\tqueue_empty\terase\told_zero\tscr_zero\tnuke\tnuke_calls\tactive_after\tmapped_after");
    run_case(0, 0, 0, false);
    run_case(1, 1, 1, false);
    run_case(3, 2, 7, true);
    run_case(11, 4, 9, true);
    run_case(80, 24, 128, false);
    return 0;
}
