#include "angband.h"
#include "obj-util.h"
#include "player.h"
#include "player-history.h"
#include "savefile.h"
#include <inttypes.h>

static struct player participant;

/* PINNED_HISTORY_READER */

int main(int argc, char **argv)
{
    if (argc != 2 || HIST_SIZE != 2) return 2;
    player = &participant;
    for (uint8_t width = 0; width <= HIST_SIZE; ++width) {
        uint8_t input[32] = {width, 1, 0, 0, 0};
        size_t used = 5;
        if (width > 0) input[used++] = 0x01;
        if (width > 1) input[used++] = 0x02;
        const uint8_t record[] = {18, 0, 0, 0, 19, 0, 20, 0, 0, 'O', 'r', 'a', 'c', 'l', 'e', 0};
        memcpy(input + used, record, sizeof(record));
        buffer = input;
        buffer_size = used + sizeof(record);
        buffer_pos = 0;
        buffer_check = 0;
        int result = read_history();
        if (result != 0 || player->hist.next != 1) return 3;
        const struct history_info *entry = &player->hist.entries[0];
        printf("%s\t%u\t%" PRIu32 "\t%" PRIu32 "\t%02x%02x\t%ld\t%d\t%d\t%u\t%s\n",
            argv[1], width, buffer_pos, buffer_check, entry->type[0], entry->type[1],
            (long)entry->turn, entry->dlev, entry->clev, entry->a_idx, entry->event);
    }
    history_clear(player);
    return 0;
}
