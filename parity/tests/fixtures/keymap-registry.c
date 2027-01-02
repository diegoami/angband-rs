#include "angband.h"
#include "ui-event.h"
#include "ui-keymap.h"

static void lookup(const char *scenario, int mode, struct keypress trigger)
{
    const struct keypress *actions = keymap_find(mode, trigger);
    printf("%s\t", scenario);
    if (!actions) {
        puts("absent");
        return;
    }
    for (size_t i = 0; ; ++i) {
        if (i) putchar(',');
        printf("%d:%u:%u", actions[i].type, actions[i].code, (unsigned)actions[i].mods);
        if (!actions[i].type) break;
    }
    putchar('\n');
}

int main(void)
{
    struct keypress trigger = { EVT_KBRD, 'x', 0 };
    struct keypress alternate_type = { EVT_MOUSE, 'x', 0 };
    struct keypress modified = { EVT_KBRD, 'x', 2 };
    struct keypress another = { EVT_KBRD, 'y', 0 };
    struct keypress first[] = {
        { EVT_KBRD, 'a', 1 }, { EVT_KBRD, 'b', 0 }, { EVT_NONE, 31, 4 }, { EVT_KBRD, 'c', 0 }, { 0 },
    };
    struct keypress replacement[] = { { EVT_KBRD, 'd', 0 }, { 0 } };
    struct keypress empty[] = { { 0 } };

    puts("scenario\tresult");
    lookup("missing", KEYMAP_MODE_ORIG, trigger);
    keymap_add(KEYMAP_MODE_ORIG, trigger, first, false);
    first[0].code = 'z';
    keymap_add(KEYMAP_MODE_ORIG, modified, replacement, true);
    keymap_add(KEYMAP_MODE_ROGUE, trigger, empty, true);
    lookup("copied", KEYMAP_MODE_ORIG, trigger);
    lookup("other_type", KEYMAP_MODE_ORIG, alternate_type);
    lookup("modified", KEYMAP_MODE_ORIG, modified);
    lookup("empty", KEYMAP_MODE_ROGUE, trigger);
    lookup("mode_isolated", KEYMAP_MODE_ROGUE, modified);
    keymap_add(KEYMAP_MODE_ORIG, alternate_type, replacement, true);
    lookup("replaced", KEYMAP_MODE_ORIG, trigger);
    keymap_add(KEYMAP_MODE_ORIG, another, replacement, false);
    lookup("other_key", KEYMAP_MODE_ORIG, another);
    printf("removed\t%d\n", keymap_remove(KEYMAP_MODE_ORIG, trigger));
    lookup("removed_lookup", KEYMAP_MODE_ORIG, trigger);
    printf("removed_again\t%d\n", keymap_remove(KEYMAP_MODE_ORIG, trigger));
    lookup("modified_remaining", KEYMAP_MODE_ORIG, modified);
    lookup("other_mode_remaining", KEYMAP_MODE_ROGUE, trigger);
    keymap_free();
    return 0;
}
