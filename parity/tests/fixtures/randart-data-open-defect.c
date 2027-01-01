#include "angband.h"
#include "datafile.h"
#include "game-event.h"
#include "init.h"
#include "obj-randart.h"
#include "player.h"
#include "z-file.h"

#include <inttypes.h>

static void observe_message(game_event_type event, game_event_data *data, void *user)
{
    if (data && prefix(data->message.msg, "Error - ")) puts(data->message.msg);
}

int main(int argc, char **argv)
{
    struct player_class *fixture_class;
    char log_path[1024], data_path[1024];
    if (argc != 4) return 2;
    bool create_file = !streq(argv[3], "no-data") && !streq(argv[3], "blocked-data-disabled");
    uint32_t seed = (uint32_t)strtoul(argv[2], NULL, 10);
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 3;
    init_angband();
    for (fixture_class = classes; fixture_class; fixture_class = fixture_class->next) {
        if (streq(fixture_class->name, "Warrior")) break;
    }
    if (!fixture_class) return 4;
    player->class = fixture_class;
    state_i = 0;
    Rand_value = 23063;
    Rand_state_init(23063);
    Rand_quick = false;
    path_build(log_path, sizeof(log_path), ANGBAND_DIR_USER, "randart.log");
    path_build(data_path, sizeof(data_path), ANGBAND_DIR_USER, "randart.txt");
    if (streq(argv[3], "blocked-log") && !dir_create(log_path)) return 5;
    if ((streq(argv[3], "blocked-data") || streq(argv[3], "blocked-data-disabled"))
            && !dir_create(data_path)) return 6;
    event_add_handler(EVENT_MESSAGE, observe_message, NULL);
    do_randart(seed, create_file);
    printf("%d\t%" PRIu32 "\t%u\t%d\t%d\n", Rand_quick, Rand_value, state_i,
        file_exists(log_path), file_exists(data_path));
    cleanup_angband();
    return 0;
}
