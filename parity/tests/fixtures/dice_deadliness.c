/* Exercise the pinned conversion with synthetic dice averages. */
#include <limits.h>
#include <stdio.h>

#include "angband.h"
#include "player-attack.h"

static void report(int average, int deadliness)
{
    int scaled = average;
    apply_deadliness(&scaled, deadliness);
    printf("dice-deadliness %d %d %d\n", average, deadliness, scaled);
}

int main(void)
{
    const int averages[] = { 1, 237 };
    for (size_t i = 0; i < sizeof(averages) / sizeof(averages[0]); ++i) {
        for (int deadliness = -151; deadliness <= 151; ++deadliness) {
            report(averages[i], deadliness);
        }
        report(averages[i], INT_MIN);
        report(averages[i], INT_MAX);
    }
    return 0;
}
