#include "angband.h"
#include "init.h"
#include "ui-event.h"
#include "ui-keymap.h"
#include "ui-prefs.h"

static void lookup(int mode, const char *encoded)
{
    struct keypress trigger[2];
    keypress_from_text(trigger, N_ELEMENTS(trigger), encoded);
    const struct keypress *actions = keymap_find(mode, trigger[0]);
    putchar('\t');
    if (!actions) {
        putchar('-');
        return;
    }
    for (size_t i = 0; ; ++i) {
        if (i) putchar(',');
        printf("%d:%u:%u", actions[i].type, actions[i].code, (unsigned)actions[i].mods);
        if (!actions[i].type) break;
    }
}

static void capture(const char *prefs)
{
    const char *name = "m6-keymap-directives-fixture.prf";
    char file[1024];
    path_build(file, sizeof(file), ANGBAND_DIR_USER, name);
    FILE *stream = fopen(file, "wb");
    if (!stream || fputs(prefs, stream) == EOF || fclose(stream)) abort();
    bool result = process_pref_file(name, true, true);
    printf("%d\t", result);
    for (const char *p = prefs; *p; ++p) printf("%02x", (unsigned char)*p);
    lookup(KEYMAP_MODE_ORIG, "x");
    lookup(KEYMAP_MODE_ROGUE, "{S}x");
    lookup(KEYMAP_MODE_ORIG, "a");
    lookup(KEYMAP_MODE_ORIG, "y");
    lookup(KEYMAP_MODE_ORIG, "[Tab]");
    lookup(KEYMAP_MODE_ROGUE, "w");
    lookup(KEYMAP_MODE_ROGUE, "x");
    putchar('\n');
    if (remove(file)) abort();
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    create_needed_dirs();
    init_angband();
    puts("result\tfile\toriginal_x\trogue_shift_x\toriginal_a\toriginal_y\toriginal_tab\trogue_w\trogue_x");
    capture("keymap-input:1:x\n"
        "keymap-act:A[Tab]{S}b\nkeymap-input:0:x\nkeymap-input:1:{S}x\n"
        "keymap-input:0:abc\n?:0\nkeymap-act:bad\nkeymap-input:0:x\n"
        "keymap-input:9:x\n?:1\nkeymap-input:0:[Tab]\n");
    capture("keymap-act\nkeymap-input:0:y\n"
        "keymap-act:\\x41\\[\nkeymap-input:0:x\n"
        "keymap-input:2:x\nkeymap-input:-1:x\nkeymap-input:0:\n");
    capture("keymap-act:abcdefghijklmnopqrstuvwxyz\nkeymap-input:1:w\n");
    keymap_free();
    cleanup_angband();
    return 0;
}
