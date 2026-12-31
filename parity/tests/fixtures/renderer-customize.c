#include <locale.h>
#include "angband.h"
#include "z-color.h"

/* The linked core already defines the copied functions. */
#define ui_entry_renderer_lookup probe_renderer_lookup
#define ui_entry_renderer_customize probe_renderer_customize

/* PINNED_RENDERER_STATE */

/* PINNED_RENDERER_LOOKUP */

/* PINNED_RENDERER_CUSTOMIZE */

/* PINNED_RENDERER_COLORS */

static void row(const char *label, int result)
{
    printf("%s\t%d", label, result);
    for (int r = 0; r < renderer_count; ++r) {
        printf("\t");
        for (int i = 0; i < 4; ++i) printf("%d,", renderers[r].colors[i]);
        printf("|");
        for (int i = 0; i < 4; ++i) printf("%d,", renderers[r].label_colors[i]);
        printf("|");
        for (int i = 0; i < 4; ++i) printf("%ld,", (long)renderers[r].symbols[i]);
    }
    puts("");
}

int main(void)
{
    static char first[] = "FIRST", second[] = "Second";
    static int colors[2][4], labels[2][4];
    static wchar_t symbols[2][5];
    static struct renderer_info table[2];
    setlocale(LC_ALL, "C.UTF-8");
    for (int r = 0; r < 2; ++r) {
        table[r].name = r ? second : first;
        table[r].colors = colors[r];
        table[r].label_colors = labels[r];
        table[r].symbols = symbols[r];
        table[r].ncolors = table[r].nlabcolors = table[r].nsym = 4;
        for (int i = 0; i < 4; ++i) {
            colors[r][i] = 90 + i;
            labels[r][i] = 80 + i;
            symbols[r][i] = L'a' + i;
        }
    }
    renderers = table;
    renderer_count = 2;

    static const char *names[] = { "FIRST", "Second", "second", "", "FIRS" };
    for (size_t i = 0; i < N_ELEMENTS(names); ++i)
        printf("lookup\t%s\t%d\n", names[i], ui_entry_renderer_lookup(names[i]));

    row("zero", ui_entry_renderer_customize(0, "rr", "rr", "zz"));
    row("past", ui_entry_renderer_customize(3, "rr", "rr", "zz"));
    row("negative", ui_entry_renderer_customize(-1, "rr", "rr", "zz"));
    row("none", ui_entry_renderer_customize(1, NULL, NULL, NULL));
    row("colors", ui_entry_renderer_customize(1, "rg", NULL, NULL));
    row("labels", ui_entry_renderer_customize(1, NULL, "bGu", NULL));
    row("symbols", ui_entry_renderer_customize(2, NULL, NULL, "xy"));
    row("long", ui_entry_renderer_customize(2, "wwwwwwww", "ddddddd", "123456"));
    row("empty", ui_entry_renderer_customize(1, "", "", ""));
    row("multibyte", ui_entry_renderer_customize(1, NULL, NULL, "\xc3\xa9\xe2\x86\x92"));
    row("invalid", ui_entry_renderer_customize(1, "sv", "Do", "q\xff"));
    return 0;
}
