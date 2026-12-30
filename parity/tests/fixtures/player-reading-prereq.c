#include "angband.h"
#include "cave.h"
#include "message.h"
#include "player.h"
#include "player-timed.h"
#include "player-util.h"

int main(void)
{
    bitflag info[SQUARE_SIZE] = { 0 };
    struct square row[1] = { { .info = info } };
    struct square *grids[] = { row };
    struct chunk level = { .width = 1, .height = 1, .squares = grids };
    int16_t timed[TMD_MAX] = { 0 };
    struct player participant = { .timed = timed };
    cave = &level;
    player = &participant;
    puts("conditions\tmode\tallowed\tmessage");
    for (unsigned conditions = 0; conditions < 16; ++conditions) {
        timed[TMD_BLIND] = (conditions & 1u) != 0;
        timed[TMD_CONFUSED] = (conditions & 4u) != 0;
        timed[TMD_AMNESIA] = (conditions & 8u) != 0;
        if (conditions & 2u) flag_off(info, SQUARE_SIZE, SQUARE_SEEN);
        else flag_on(info, SQUARE_SIZE, SQUARE_SEEN);
        for (int mode = 0; mode < 4; ++mode) {
            messages_init();
            timed[TMD_COMMAND] = mode == 3;
            bool allowed = mode < 2 ? player_can_read(&participant, mode == 1) : player_can_read_prereq();
            const char *message = message_str(0);
            printf("%u\t%d\t%d\t%s\n", conditions, mode, allowed, *message ? message : "-");
            messages_free();
        }
    }
    cave = NULL;
    player = NULL;
    return 0;
}
