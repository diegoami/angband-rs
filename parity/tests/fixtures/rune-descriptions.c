#include "angband.h"
#include "obj-knowledge.h"
#include "obj-curse.h"
#include "object.h"
#include "z-form.h"

/* The capture script inserts the pinned function and a private rune table. */
/* PINNED_RUNE_DESCRIPTION */

int main(void)
{
    static struct curse test_curses[3] = {
        [1] = { .desc = "changes a separate record" },
        [2] = { .desc = "temporarily reduces power" },
    };
    static struct rune test_runes[] = {
        { RUNE_VAR_COMBAT, COMBAT_RUNE_TO_A, 0, "armor" },
        { RUNE_VAR_COMBAT, COMBAT_RUNE_TO_H, 0, "hit" },
        { RUNE_VAR_COMBAT, COMBAT_RUNE_TO_D, 0, "damage" },
        { RUNE_VAR_COMBAT, COMBAT_RUNE_MAX, 0, "unknown" },
        { RUNE_VAR_MOD, 0, 0, "agility" },
        { RUNE_VAR_RESIST, 0, 0, "cold" },
        { RUNE_VAR_BRAND, 1, 0, "frost" },
        { RUNE_VAR_SLAY, 1, 0, "insects" },
        { RUNE_VAR_CURSE, 2, 0, "test curse" },
        { RUNE_VAR_FLAG, 1, 0, "steady balance" },
        { RUNE_VAR_MOD, 1, 0, NULL },
        { RUNE_VAR_CURSE, 0, 0, "missing description" },
    };
    size_t i;

    rune_list = test_runes;
    curses = test_curses;
    for (i = 0; i < N_ELEMENTS(test_runes); ++i) {
        const char *description = capture_rune_desc(i);
        printf("%zu\t%s\n", i, description ? description : "<none>");
    }
    return 0;
}
