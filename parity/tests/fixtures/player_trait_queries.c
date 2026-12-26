/* Synthetic inputs for the pinned C player trait queries. */
#include <stdio.h>

#include "angband.h"
#include "cmd-core.h"
#include "player-spell.h"
#include "player-timed.h"

static void report_flags(const char *label, const bitflag flags[OF_SIZE])
{
    printf("player-trait %s", label);
    for (size_t i = 0; i < OF_SIZE; ++i) {
        printf(" %u", (unsigned)flags[i]);
    }
    putchar('\n');
}

static void intrinsic_flags(void)
{
    struct player_race race = { 0 };
    struct player_class class = { 0 };
    struct player player = { .race = &race, .class = &class, .lev = 29 };
    bitflag flags[OF_SIZE] = { 0 };
    of_on(race.flags, OF_REGEN);
    of_on(class.flags, OF_FREE_ACT);
    of_on(player.state.flags, OF_HOLD_LIFE);
    pf_on(class.pflags, PF_BRAVERY_30);
    pf_on(player.state.pflags, PF_BRAVERY_30);
    of_on(flags, OF_FEATHER);

    player_flags(&player, flags);
    report_flags("level-29", flags);
    player.lev = 30;
    player_flags(&player, flags);
    report_flags("level-30", flags);
    pf_off(player.state.pflags, PF_BRAVERY_30);
    player_flags(&player, flags);
    report_flags("class-only-bravery", flags);
}

static void timed_flags(void)
{
    int16_t timed[TMD_MAX] = { 0 };
    struct player player = { .timed = timed };
    bitflag flags[OF_SIZE] = { 0 };
    timed_effects[TMD_SINVIS].oflag_dup = OF_SEE_INVIS;
    timed_effects[TMD_BOLD].oflag_dup = OF_PROT_FEAR;
    timed_effects[TMD_OPP_CONF].oflag_dup = OF_PROT_CONF;
    timed_effects[TMD_TRAPSAFE].oflag_dup = OF_TRAP_IMMUNE;
    timed_effects[TMD_FAST].oflag_dup = OF_NONE;
    timed[TMD_SINVIS] = 4;
    timed[TMD_BOLD] = -1;
    timed[TMD_TRAPSAFE] = 8;
    timed[TMD_FAST] = 1;
    of_on(flags, OF_FREE_ACT);

    player_flags_timed(&player, flags);
    report_flags("timed", flags);
    of_on(flags, OF_TRAP_IMMUNE);
    player_flags_timed(&player, flags);
    report_flags("timed-with-existing-immunity", flags);
}

static void report_realms(const char *label, struct player_class *class)
{
    int count = -1;
    struct magic_realm *realm = class_magic_realms(class, &count);
    printf("player-trait %s %d", label, count);
    while (realm) {
        struct magic_realm *next = realm->next;
        printf(" %d", realm->stat);
        mem_free(realm);
        realm = next;
    }
    putchar('\n');
}

static void class_realms(void)
{
    struct magic_realm realms[] = {
        { .name = "ember", .stat = 11 }, { .name = "tide", .stat = 22 },
        { .name = "ember", .stat = 33 }, { .name = "Ember", .stat = 44 },
        { .name = "unused", .stat = 55 },
    };
    struct class_book books[] = {
        { .realm = &realms[0] }, { .realm = &realms[1] }, { .realm = &realms[2] },
        { .realm = &realms[1] }, { .realm = &realms[3] }, { .realm = &realms[4] },
    };
    struct player_class class = {
        .magic = { .num_books = 5, .books = books, .total_spells = 1 },
    };
    report_realms("class-realms", &class);
    class.magic.total_spells = 0;
    report_realms("no-spell-realms", &class);
}

int main(void)
{
    intrinsic_flags();
    timed_flags();
    class_realms();
    return 0;
}
