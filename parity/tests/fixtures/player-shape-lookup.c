#include "angband.h"
#include "message.h"
#include "player.h"
#include "player-util.h"

int main(void)
{
    struct player_shape entries[] = {
        { .name = "normal", .sidx = 7 },
        { .name = "Normal", .sidx = 9 },
        { .name = "Mirage", .sidx = 9 },
        { .name = "Quartz", .sidx = -4 },
    };
    for (size_t i = 1; i < N_ELEMENTS(entries); ++i) entries[i - 1].next = &entries[i];
    shapes = entries;
    puts("kind\tinput\tresult\tmessage");
    const int indexes[] = {7, 9, -4, 0, -1, 200};
    for (size_t i = 0; i < N_ELEMENTS(indexes); ++i) {
        messages_init();
        const struct player_shape *found = player_shape_by_idx(indexes[i]);
        const char *message = message_str(0);
        printf("lookup\t%d\t%s\t%s\n", indexes[i], found ? found->name : "-", *message ? message : "-");
        messages_free();
    }

    struct player actor = { 0 };
    for (size_t i = 0; i < N_ELEMENTS(entries); ++i) {
        actor.shape = &entries[i];
        printf("changed\t%zu\t%d\t-\n", i, player_is_shapechanged(&actor));
    }
    shapes = NULL;
    return 0;
}
