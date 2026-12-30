#include "angband.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "monster.h"
#include "player.h"
#include "player-quest.h"
#include "savefile.h"
#include "z-util.h"
#include "z-virt.h"
#include <inttypes.h>
#include <setjmp.h>

/* PINNED_QUEST_READER */

static jmp_buf failed_read;
static struct player actor;
static struct monster_race quest_races[] = { { .ridx = 7 }, { .ridx = 19 }, { .ridx = 41 } };
static struct quest definitions[] = {
    { .name = "Alpha", .level = 19, .race = &quest_races[0], .max_num = 3 },
    { .name = "Beta", .level = 48, .race = &quest_races[1], .max_num = 6 },
    { .name = "Gamma", .level = 99, .race = &quest_races[2], .max_num = 11 },
};
static char notes[1024];
static size_t notes_count;

static void observe_quit(const char *error)
{
    if (!error || strcmp(error, "Broken savefile - probably from a development version")) exit(2);
    longjmp(failed_read, 1);
}

static void observe_note(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event != EVENT_INITSTATUS || !data || data->message.type != MSG_BIRTH) exit(3);
    size_t position = strlen(notes);
    int added = snprintf(notes + position, sizeof(notes) - position, "%s%s", notes_count++ ? ";" : "",
        data->message.msg);
    if (added < 0 || (size_t)added >= sizeof(notes) - position) exit(4);
}

static void run(const char *name, uint8_t *input, uint32_t length)
{
    player_quests_reset(&actor);
    for (size_t j = 0; j < N_ELEMENTS(definitions); ++j) {
        actor.quests[j].level = 150 + j;
        actor.quests[j].cur_num = 20 + j;
    }
    string_free(actor.quests[0].name);
    actor.quests[0].name = string_make("Old quest");

    notes[0] = '\0';
    notes_count = 0;
    buffer = input;
    buffer_size = length;
    buffer_pos = 0;
    buffer_check = UINT32_MAX - 100;
    const char *result;
    if (setjmp(failed_read)) {
        result = "broken";
    } else {
        int status = rd_quests();
        if (status != 0 && status != -1) exit(5);
        result = status == 0 ? "ok" : "oversized";
    }

    printf("quests\t%s\t", name);
    for (size_t j = 0; j < length; ++j) printf("%02x", (unsigned)input[j]);
    printf("\t%s\t%" PRIu32 "\t%" PRIu32 "\t%zu\t%s\t", result, buffer_pos, buffer_check, notes_count, notes);
    for (size_t j = 0; j < N_ELEMENTS(definitions); ++j) {
        const struct quest *quest = &actor.quests[j];
        printf("%s%s:%u:%d:%d:%u", j ? ";" : "", quest->name, (unsigned)quest->level,
            quest->cur_num, quest->max_num, (unsigned)quest->race->ridx);
    }
    putchar('\n');
    player_quests_free(&actor);
    actor.quests = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .quest_max = N_ELEMENTS(definitions) };
    z_info = &constants;
    quests = definitions;
    player = &actor;
    quit_aux = observe_quit;
    event_add_handler(EVENT_INITSTATUS, observe_note, NULL);
    puts("block\tcase\tinput\tresult\tposition\tchecksum\tstatus_notes\tstatus_text\tstate");

    uint8_t input[] = { 3, 0, 0, 255, 255, 128, 128, 0, 255, 20, 2, 1 };
    for (uint32_t j = 0; j <= sizeof(input); ++j) run("all-quests-prefix", input, j);
    input[0] = 0;
    run("reset-only", input, sizeof(input));
    input[0] = 2;
    run("retains-last-definition", input, sizeof(input));
    input[0] = 4;
    run("oversized-keeps-state", input, sizeof(input));
    input[0] = input[1] = 255;
    run("u16-oversized", input, 2);

    event_remove_handler(EVENT_INITSTATUS, observe_note, NULL);
    quit_aux = NULL;
    return 0;
}
