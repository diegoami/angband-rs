/* Capture synthetic-name counterparts of the pinned monster/desc calls. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "game-input.h"
#include "mon-desc.h"

static const char *replay_case;

/* Preserve case, spacing, punctuation, vowel class, and the final 's'. */
static void replay_alias(char *alias, const char *name)
{
    size_t i;
    for (i = 0; name[i]; ++i) {
        char ch = name[i];
        if (ch >= 'A' && ch <= 'Z') {
            ch = strchr("AEIOU", ch) ? 'A' : 'M';
        } else if (ch >= 'a' && ch <= 'z' && (ch != 's' || name[i + 1])) {
            ch = strchr("aeiou", ch) ? 'a' : 'm';
        }
        alias[i] = ch;
    }
    alias[i] = '\0';
}

static void replay_record(const char *operation, size_t capacity, size_t max,
        int argument, int flags, bool visible, bool in_panel,
        const char *name, const char *plural, const char *before,
        const char *observed)
{
    const char *end = memchr(observed, '\0', max);
    if (!end || memcmp(end + 1, before + (end - observed) + 1,
            capacity - (size_t)(end - observed) - 1) != 0) {
        fprintf(stderr, "invalid captured output for %s (%s)\n", replay_case, operation);
        exit(EXIT_FAILURE);
    }
    printf("MONSTER_DESC_REPLAY\t%s\t%s\t%zu\t%zu\t%d\t%d\t%d\t%d\t%s\t%s\t%s\n",
        replay_case, operation, capacity, max, argument, flags, visible,
        in_panel, name, plural, observed);
}

static void replay_plural_aux(char *buf, size_t capacity, size_t max)
{
    char before[capacity], observed[capacity];
    memcpy(before, buf, capacity);
    replay_alias(before, buf);
    memcpy(observed, before, capacity);
    plural_aux(observed, max);
    replay_record("plural", capacity, max, 0, 0, false, false,
        before, "", before, observed);
    plural_aux(buf, max);
}

static void replay_get_mon_name(char *buf, size_t capacity, size_t max,
        const struct monster_race *race, int count)
{
    char name[strlen(race->name) + 1];
    char plural[race->plural ? strlen(race->plural) + 1 : 1];
    char observed[capacity];
    struct monster_race copy = *race;
    replay_alias(name, race->name);
    replay_alias(plural, race->plural ? race->plural : "");
    copy.name = name;
    copy.plural = race->plural ? plural : NULL;
    memcpy(observed, buf, capacity);
    get_mon_name(observed, max, &copy, count);
    replay_record("name", capacity, max, count, rf_has(race->flags, RF_UNIQUE),
        false, false, name, plural, buf, observed);
    get_mon_name(buf, max, race, count);
}

static void replay_monster_desc(char *buf, size_t capacity, size_t max,
        const struct monster *mon, int mode)
{
    struct monster copy = *mon;
    struct monster_race race = *mon->race;
    char name[strlen(race.name) + 1], observed[capacity];
    int flags = rf_has(race.flags, RF_UNIQUE) | (rf_has(race.flags, RF_MALE) << 1)
        | (rf_has(race.flags, RF_FEMALE) << 2) | (rf_has(race.flags, RF_NAME_COMMA) << 3);
    replay_alias(name, race.name);
    race.name = name;
    copy.race = &race;
    memcpy(observed, buf, capacity);
    monster_desc(observed, max, &copy, mode);
    replay_record("description", capacity, max, mode, flags,
        mflag_has(mon->mflag, MFLAG_VISIBLE), panel_contains(mon->grid.y, mon->grid.x),
        name, "", buf, observed);
    monster_desc(buf, max, mon, mode);
}
