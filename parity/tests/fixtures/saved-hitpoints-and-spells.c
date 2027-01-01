#include "angband.h"
#include "cmd-core.h"
#include "game-event.h"
#include "message.h"
#include "player.h"
#include "player-spell.h"
#include "savefile.h"
#include "z-util.h"
#include "z-virt.h"
#include <inttypes.h>
#include <setjmp.h>

/* PINNED_PLAYER_BLOCK_READERS */

static jmp_buf failed_read;
static struct player saved_player;
static struct player_class saved_class;
static uint8_t existing_flags[] = {7, 80};
static uint8_t existing_order[] = {82, 9};
static unsigned note_count;
static int note_kind;
static char note_text[128];

static void observe_quit(const char *error)
{
    if (!error || strcmp(error, "Broken savefile - probably from a development version")) {
        exit(2);
    }
    longjmp(failed_read, 1);
}

static void observe_note(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event != EVENT_INITSTATUS || !data || data->message.type != MSG_BIRTH) exit(3);
    ++note_count;
    note_kind = data->message.type;
    snprintf(note_text, sizeof(note_text), "%s", data->message.msg);
}

static void emit_bytes(const uint8_t *bytes, size_t count)
{
    for (size_t j = 0; j < count; ++j) printf("%02x", (unsigned)bytes[j]);
}

static void run(const char *which, const char *name, int (*decode)(void), int spells,
                uint8_t *input, uint32_t length)
{
    memset(&saved_player, 0, sizeof(saved_player));
    for (int j = 0; j < PY_MAX_LEVEL; ++j) saved_player.player_hp[j] = 1777 + j;
    saved_player.class = &saved_class;
    saved_player.spell_flags = existing_flags;
    saved_player.spell_order = existing_order;
    saved_class.magic.total_spells = spells;
    player = &saved_player;

    note_count = 0;
    note_kind = -1;
    note_text[0] = '\0';
    buffer = input;
    buffer_size = length;
    buffer_pos = 0;
    buffer_check = UINT32_MAX - 100;
    const char *result;
    if (setjmp(failed_read)) {
        result = "broken";
    } else {
        int status = decode();
        if (status != 0 && status != -1) exit(4);
        result = status == 0 ? "ok" : "oversized";
    }

    printf("%s\t%s\t%d\t", which, name, spells);
    emit_bytes(input, length);
    printf("\t%s\t%" PRIu32 "\t%" PRIu32 "\t%u\t%d\t%s\t",
        result, buffer_pos, buffer_check, note_count, note_kind, note_text);
    bool initialized = saved_player.spell_flags != existing_flags;
    if (initialized != (saved_player.spell_order != existing_order)) exit(5);
    if (decode == rd_player_hp) {
        for (int j = 0; j < PY_MAX_LEVEL; ++j) {
            printf("%s%d", j ? "," : "", (int)saved_player.player_hp[j]);
        }
    } else {
        int length = initialized ? spells : (int)sizeof(existing_flags);
        printf("%d:", initialized);
        emit_bytes(saved_player.spell_flags, length);
        putchar(':');
        emit_bytes(saved_player.spell_order, length);
    }
    putchar('\n');
    if (initialized) {
        mem_free(saved_player.spell_flags);
        mem_free(saved_player.spell_order);
    }
}

int main(void)
{
    quit_aux = observe_quit;
    event_add_handler(EVENT_INITSTATUS, observe_note, NULL);
    puts("block\tcase\tclass_spells\tinput\tresult\tposition\tchecksum\tstatus_notes\tstatus_kind\tstatus_text\tstate");

    uint8_t hp[] = {3, 0, 0, 128, 255, 127, 255, 255, 90};
    for (uint32_t j = 0; j <= sizeof(hp); ++j) {
        run("hitpoints", "signed-prefix", rd_player_hp, 0, hp, j);
    }
    uint8_t max_hp[2 + 2 * PY_MAX_LEVEL] = {PY_MAX_LEVEL, 0};
    for (unsigned j = 2; j < sizeof(max_hp); ++j) max_hp[j] = (uint8_t)(7 * j + 19);
    run("hitpoints", "maximum-count", rd_player_hp, 0, max_hp, sizeof(max_hp));
    max_hp[0] = PY_MAX_LEVEL + 1;
    run("hitpoints", "oversized", rd_player_hp, 0, max_hp, 5);
    max_hp[0] = max_hp[1] = 255;
    run("hitpoints", "u16-oversized", rd_player_hp, 0, max_hp, 2);
    uint8_t empty[] = {0, 0, 99};
    run("hitpoints", "empty", rd_player_hp, 0, empty, sizeof(empty));

    uint8_t spells[] = {3, 0, 0, 128, 255, 99, 2, 0, 90};
    for (uint32_t j = 0; j <= sizeof(spells); ++j) {
        run("spells", "partial-class-prefix", rd_player_spells, 5, spells, j);
    }
    run("spells", "all-spells", rd_player_spells, 3, spells, sizeof(spells));
    run("spells", "oversized", rd_player_spells, 2, spells, sizeof(spells));
    run("spells", "noncaster-oversized", rd_player_spells, 0, spells, sizeof(spells));
    run("spells", "empty-caster", rd_player_spells, 5, empty, sizeof(empty));
    run("spells", "empty-noncaster", rd_player_spells, 0, empty, sizeof(empty));

    quit_aux = NULL;
    return 0;
}
