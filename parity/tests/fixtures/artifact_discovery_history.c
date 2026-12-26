/* Exercise discovery and reveal in the pinned ledger using synthetic records. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-tval.h"
#include "player-history.h"

enum { CURSED = 1, LONG_NAME = 2, WIDE_INDEX = 263 };

static void report(const struct player *p, const char *label, size_t index)
{
    const struct history_info *entry = &p->hist.entries[index];
    size_t i;
    printf("artifact-discovery-history %s %zu %zu %u %d %d %d %" PRIu32 " ",
           label, p->hist.next, index, (unsigned)entry->a_idx,
           entry->dlev, entry->clev, entry->turn, Rand_value);
    for (i = 0; i < HIST_SIZE; ++i) printf("%02x", (unsigned)entry->type[i]);
    printf(" ");
    for (i = 0; entry->event[i]; ++i) printf("%02x", (unsigned)(unsigned char)entry->event[i]);
    printf("\n");
}

int main(void)
{
    struct angband_constants constants = { .k_max = 3, .a_max = WIDE_INDEX + 1, .curse_max = 2 };
    struct object_base base = { 0 };
    int kind_curses[2] = { 0, 7 };
    int artifact_curses[2] = { 0, 9 };
    struct object curse_object = { .time = { .base = 20, .dice = 1, .sides = 4 } };
    struct curse curse_templates[2] = { { 0 }, { .obj = &curse_object } };
    struct object_kind kinds[3] = {
        { 0 },
        { .kidx = 1, .tval = TV_LIGHT, .sval = 1, .base = &base, .name = "& Test frame~", .aware = true, .curses = kind_curses },
        { .kidx = 2, .tval = TV_LIGHT, .sval = 2, .base = &base, .name = "& Test frame~", .aware = true }
    };
    char long_name[128];
    struct artifact artifacts[WIDE_INDEX + 1] = {
        [CURSED] = { .aidx = CURSED, .name = "Cobalt One", .tval = TV_LIGHT, .sval = 1, .curses = artifact_curses },
        [LONG_NAME] = { .aidx = LONG_NAME, .name = long_name, .tval = TV_LIGHT, .sval = 2 },
        [WIDE_INDEX] = { .aidx = WIDE_INDEX, .name = "Far index", .tval = TV_LIGHT, .sval = 2 },
    };
    struct player actor = { .depth = -7, .lev = 33, .total_energy = 1299 };
    bitflag earlier[HIST_SIZE], latest[HIST_SIZE];

    memset(long_name, 'q', 57);
    strcpy(long_name + 57, "\xc3\xa9 followed by more synthetic text");
    z_info = &constants;
    k_info = kinds;
    a_info = artifacts;
    curses = curse_templates;
    Rand_quick = true;

    Rand_value = 7693;
    history_find_artifact(&actor, &artifacts[CURSED]);
    report(&actor, "new-cursed", 0);

    actor.depth = 28;
    actor.lev = 43;
    actor.total_energy = 2578;
    Rand_value = 21;
    history_find_artifact(&actor, &artifacts[CURSED]);
    report(&actor, "already-visible", 0);

    hist_wipe(earlier);
    hist_on(earlier, HIST_ARTIFACT_UNKNOWN);
    hist_copy(latest, earlier);
    hist_on(latest, HIST_ARTIFACT_LOST);
    hist_on(latest, HIST_USER_INPUT);
    if (!history_add_full(&actor, earlier, 1, 10, 12, 31, "earlier match") ||
        !history_add_full(&actor, latest, 1, 14, 18, 54, "latest match") ||
        !history_add_full(&actor, earlier, 7, 21, 22, 87, "unrelated entry")) abort();
    Rand_value = 32;
    history_find_artifact(&actor, &artifacts[CURSED]);
    report(&actor, "older-duplicate", 1);
    report(&actor, "revealed-duplicate", 2);
    report(&actor, "unrelated", 3);

    Rand_value = 43;
    history_find_artifact(&actor, &artifacts[LONG_NAME]);
    report(&actor, "bounded-bytes", 4);

    Rand_value = 54;
    history_find_artifact(&actor, &artifacts[WIDE_INDEX]);
    report(&actor, "wide-index", 5);
    report(&actor, "low-index-unchanged", 3);
    if (kinds[1].everseen || kinds[2].everseen) abort();

    history_clear(&actor);
    return 0;
}
