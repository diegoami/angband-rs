#include "angband.h"
#include "player.h"
#include "player-calcs.h"

int main(void)
{
    puts("index\tprotection");
    for (int i = 0; i < STAT_RANGE; ++i) {
        printf("%d\t%d\n", i, adj_dex_safe[i]);
    }
    return 0;
}
