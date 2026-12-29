#include "angband.h"
#include "player.h"
#include "player-util.h"

int main(void)
{
    const int16_t counts[] = { INT16_MIN, -3, -2, -1, 0, 1, 9999, INT16_MAX };
    struct player participant = { 0 };
    printf("initial\t%d\n", player_get_resting_repeat_count(NULL));
    for (size_t i = 0; i < N_ELEMENTS(counts); ++i) {
        struct player *p = i % 2 ? &participant : NULL;
        int before = player_get_resting_repeat_count(p);
        player_set_resting_repeat_count(p, counts[i]);
        printf("%d\t%d\t%d\n", counts[i], before, player_get_resting_repeat_count(p));
    }
    return 0;
}
