#include "angband.h"
#include "game-event.h"
#include "savefile.h"
#include "z-file.h"
#include "z-form.h"

/* PINNED_SAVE_DISPATCH */

static int observe_block(int id, int status)
{
    const int first = buffer_size ? buffer[0] : -1;
    const int last = buffer_size ? buffer[buffer_size - 1] : -1;
    printf("D%d:%u:%d:%d|", id, buffer_size, first, last);
    return status;
}

static int load_one(void) { return observe_block(1, 0); }
static int load_two(void) { return observe_block(2, 0); }
static int load_reject(void) { return observe_block(3, 1); }

static void observe_note(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event != EVENT_INITSTATUS || !data) exit(4);
    printf("N%s|", data->message.msg);
}

int main(int argc, char **argv)
{
    const struct blockinfo loaders[] = {
        { "data", load_one, 1 },
        { "data", load_two, 2 },
        { "data", load_reject, 1 },
        { "reject", load_reject, 1 },
        { "", NULL, 0 },
    };
    event_add_handler(EVENT_INITSTATUS, observe_note, NULL);
    for (int i = 1; i < argc; ++i) {
        ang_file *file = file_open(argv[i], MODE_READ, FTYPE_RAW);
        if (!file) return 2;
        bool result = try_load(file, loaders);
        printf("R%d\n", result);
        file_close(file);
    }
    event_remove_handler(EVENT_INITSTATUS, observe_note, NULL);
    return 0;
}
