#include "angband.h"
#include "buildid.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "player.h"
#include "score.h"

#include <sys/stat.h>

static unsigned flushes;

static void observe_flush(game_event_type event, game_event_data *data, void *user)
{
    (void)data;
    (void)user;
    if (event != EVENT_MESSAGE_FLUSH) abort();
    ++flushes;
}

static void filename(char *path, size_t capacity, const char *leaf)
{
    if (snprintf(path, capacity, "%s/%s", ANGBAND_DIR_SCORES, leaf) >= (int)capacity) abort();
}

static void print_file(const char *leaf)
{
    char path[1024];
    filename(path, sizeof(path), leaf);
    FILE *file = fopen(path, "rb");
    if (!file) {
        putchar('-');
        return;
    }
    int byte;
    while ((byte = fgetc(file)) != EOF) printf("%02x", (unsigned)byte);
    if (ferror(file) || fclose(file)) abort();
}

static void capture(int index, int gold, const char *reason, bool cheat, bool wizard,
        bool winner, bool locked, bool block_file)
{
    struct player_race race = { .ridx = 3 };
    struct player_class class = { .cidx = 4 };
    struct player subject = {
        .max_exp = 200 + index, .au = gold, .lev = 6, .max_lev = 7,
        .depth = 8, .max_depth = 9, .race = &race, .class = &class,
        .total_winner = winner, .noscore = wizard ? NOSCORE_DEBUG : 0,
    };
    if (cheat) subject.opts.opt[OPT_score_hear] = true;
    snprintf(subject.full_name, sizeof(subject.full_name), "Fixture %d", index);
    my_strcpy(subject.died_from, reason, sizeof(subject.died_from));
    turn = 100 + index;
    player_uid = 87;
    messages_free();
    messages_init();
    flushes = 0;

    char lock_path[1024];
    char new_path[1024];
    filename(lock_path, sizeof(lock_path), "scores.lok");
    filename(new_path, sizeof(new_path), "scores.new");
    if (locked) {
        FILE *lock = fopen(lock_path, "wb");
        if (!lock || fputs("external", lock) == EOF || fclose(lock)) abort();
    }
    if (block_file && mkdir(new_path, 0700)) abort();
    enter_score(&subject, NULL);
    printf("%d\t%s\t%u\t", index, messages_num() ? message_str(0) : "-", flushes);
    print_file("scores.raw");
    putchar('\t');
    print_file("scores.old");
    putchar('\t');
    print_file("scores.lok");
    printf("\t%d\n", file_exists(new_path));
    if (locked && remove(lock_path)) abort();
    if (block_file && remove(new_path)) abort();
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    ANGBAND_DIR_SCORES = argv[1];
    messages_init();
    event_add_handler(EVENT_MESSAGE_FLUSH, observe_flush, NULL);
    puts(buildid);
    puts("case\tmessage\tflushes\traw\told\tlock\tnew_exists");
    capture(0, 27, "test", false, false, false, false, false);
    capture(1, 45, "test", false, false, false, false, false);
    capture(2, 33, "test", true, false, false, false, false);
    capture(3, 26, "test", false, true, false, false, false);
    capture(4, 17, "Interrupting", false, false, false, false, false);
    capture(5, 15, "Retiring", false, false, false, false, false);
    capture(6, 14, "Retiring", false, false, true, false, false);
    capture(7, 21, "test", false, false, false, true, false);
    capture(8, 24, "test", false, false, false, false, true);
    event_remove_handler(EVENT_MESSAGE_FLUSH, observe_flush, NULL);
    messages_free();
    return 0;
}
