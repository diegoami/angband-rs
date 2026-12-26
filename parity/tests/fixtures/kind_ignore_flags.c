/* Compare kind ignore preference changes with the pinned C functions. */
#include <inttypes.h>

#include "object.h"
#include "obj-ignore.h"
#include "player-calcs.h"

static void report(const char *test, const struct object_kind *kind)
{
    printf("kind-ignore %s %u %d %d %" PRIu32 "\n", test, (unsigned) kind->ignore,
        kind_is_ignored_aware(kind), kind_is_ignored_unaware(kind), player->upkeep->notice);
}

int main(void)
{
    const uint32_t initial_notice = UINT32_C(0x80000000) | PN_COMBINE | PN_MON_MESSAGE;
    static struct player_upkeep upkeep;
    static struct player test_player = { .upkeep = &upkeep };
    struct object_kind kind = { .ignore = 0x80 };
    player = &test_player;

    upkeep.notice = initial_notice;
    report("unrelated-kind-bit", &kind);

    kind_ignore_when_aware(&kind);
    report("aware-only", &kind);

    upkeep.notice = initial_notice;
    kind_ignore_when_aware(&kind);
    report("repeat-aware", &kind);

    kind.aware = true;
    upkeep.notice = initial_notice;
    kind_ignore_when_unaware(&kind);
    report("both-preferences", &kind);

    upkeep.notice = initial_notice;
    kind_ignore_clear(&kind);
    report("clear-both", &kind);

    upkeep.notice = initial_notice;
    kind_ignore_clear(&kind);
    report("clear-empty", &kind);

    upkeep.notice = initial_notice;
    kind_ignore_when_unaware(&kind);
    report("unaware-only", &kind);
    return 0;
}
