#include "angband.h"
#include "parser.h"
#include "ui-display.h"
#include "ui-prefs.h"
#include <inttypes.h>

/* PINNED_WINDOW_PARSER */

static void sample(struct parser *p, struct prefs_data *prefs, bool bypass, const char *line)
{
    prefs->bypass = bypass;
    enum parser_error result = parser_parse(p, line);
    uint32_t touched = 0;
    for (unsigned index = 0; index < ANGBAND_TERM_MAX; index++) {
        if (prefs->loaded_window_flag[index]) touched |= UINT32_C(1) << index;
    }
    printf("%d\t%s\t%d\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32 "\n",
        bypass, line, result, touched, prefs->window_flags[1],
        prefs->window_flags[4], prefs->window_flags[7]);
}

int main(void)
{
    struct parser *p = parser_new();
    struct prefs_data prefs = {0};
    parser_setpriv(p, &prefs);
    parser_reg(p, "window int window uint flag uint value", parse_prefs_window);
    puts("bypass\tdirective\tresult\ttouched\twindow1\twindow4\twindow7");
    sample(p, &prefs, false, "window:0:1:1");
    sample(p, &prefs, false, "window:-1:1:1");
    sample(p, &prefs, false, "window:8:1:1");
    sample(p, &prefs, true, "window:8:32:1");
    sample(p, &prefs, false, "window:1:32:1");
    sample(p, &prefs, false, "window:4:31:1");
    sample(p, &prefs, false, "window:1:0:1");
    sample(p, &prefs, true, "window:1:0:0");
    sample(p, &prefs, false, "window:1:13:2");
    sample(p, &prefs, false, "window:1:0:0");
    sample(p, &prefs, false, "window:1:14:1");
    sample(p, &prefs, false, "window:1:15:1");
    sample(p, &prefs, false, "window:4:12:4294967295");
    sample(p, &prefs, false, "window:7:1:1");
    sample(p, &prefs, false, "window:7:1:1");
    sample(p, &prefs, false, "window:7:1:0");
    sample(p, &prefs, false, "window:4:12:0");
    sample(p, &prefs, false, "window:1:13:0");
    sample(p, &prefs, false, "window:1:-1:1");
    sample(p, &prefs, false, "window:1:12");
    parser_destroy(p);
    return 0;
}
