/* Synthetic inputs for the pinned C history ledger. */
#include <stdio.h>
#include <string.h>

#include "angband.h"
#include "object.h"
#include "player-history.h"

static void report_counts(const char *label, const struct player_history *h)
{
    printf("history-ledger %s %zu %zu\n", label, h->next, h->length);
}

static void report_entry(const char *label, const struct history_info *entry)
{
    size_t len = strlen(entry->event);
    printf("history-ledger %s %u %d %d %d %zu %u\n", label,
        (unsigned)entry->a_idx, entry->dlev, entry->clev, entry->turn, len,
        len ? (unsigned char)entry->event[len - 1] : 0U);
}

int main(void)
{
    struct player player = { .depth = -7, .lev = 33 };
    bitflag flags[HIST_SIZE];
    hist_wipe(flags);
    hist_on(flags, HIST_ARTIFACT_UNKNOWN);
    hist_on(flags, HIST_USER_INPUT);
    char long_text[85];
    memset(long_text, 'x', sizeof(long_text));
    long_text[78] = 'z';
    long_text[79] = 'q';
    long_text[84] = '\0';
    history_add_full(&player, flags, 263, 65533, 65566, -87, long_text);
    report_counts("initial", &player.hist);
    report_entry("explicit-fields", &player.hist.entries[0]);

    for (unsigned turn = 1; turn < 40; ++turn) {
        player.total_energy = turn * 100 + 99;
        history_add(&player, "sample", HIST_GENERIC);
        if (turn == 19) report_counts("initial-full", &player.hist);
        if (turn == 20) report_counts("first-expansion", &player.hist);
    }
    report_counts("expanded-full", &player.hist);
    report_entry("current-player", &player.hist.entries[39]);

    struct artifact artifact = { .aidx = 7 };
    hist_wipe(flags);
    hist_on(flags, HIST_ARTIFACT_UNKNOWN);
    hist_on(flags, HIST_ARTIFACT_LOST);
    player.total_energy = 7799;
    history_add_full(&player, flags, artifact.aidx, player.depth, player.lev,
        player.total_energy / 100, "duplicate");
    report_counts("second-expansion", &player.hist);
    /* A matching entry takes the reveal branch without naming the item. */
    history_find_artifact(&player, &artifact);
    const struct history_info *first = &player.hist.entries[0];
    const struct history_info *latest = &player.hist.entries[40];
    report_entry("current-artifact", latest);
    printf("history-ledger reveal %d %d %d %d %zu\n",
        hist_has(first->type, HIST_ARTIFACT_UNKNOWN),
        hist_has(latest->type, HIST_ARTIFACT_UNKNOWN),
        hist_has(latest->type, HIST_ARTIFACT_KNOWN),
        hist_has(latest->type, HIST_ARTIFACT_LOST), player.hist.next);
    history_clear(&player);
    return 0;
}
