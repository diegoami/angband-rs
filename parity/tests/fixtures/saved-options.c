#include "angband.h"
#include "option.h"
#include "player.h"
#include "savefile.h"
#include "ui-term.h"
#include "z-util.h"
#include <inttypes.h>
#include <setjmp.h>

static jmp_buf failed_read;
static struct player saved_player;
static term primary;
static term alternate;

static void observe_quit(const char *error)
{
    if (!error || strcmp(error, "Broken savefile - probably from a development version")) {
        exit(2);
    }
    longjmp(failed_read, 1);
}

static uint8_t *put_option(uint8_t *end, const char *name, uint8_t value)
{
    size_t length = strlen(name) + 1;
    memcpy(end, name, length);
    end[length] = value;
    return end + length + 1;
}

static void run(const char *name, bool with_primary, uint8_t *input, uint32_t length)
{
    memset(&saved_player, 0, sizeof(saved_player));
    player = &saved_player;
    saved_player.opts.delay_factor = 19;
    saved_player.opts.hitpoint_warn = 4;
    saved_player.opts.lazymove_delay = 21;
    saved_player.opts.opt[OPT_pickup_inven] = true;
    saved_player.opts.opt[OPT_birth_connect_stairs] = true;
    primary.sidebar_mode = SIDEBAR_TOP;
    alternate.sidebar_mode = SIDEBAR_NONE;
    angband_term[0] = with_primary ? &primary : NULL;
    angband_term[1] = &alternate;
    Term = &alternate;

    buffer = input;
    buffer_size = length;
    buffer_pos = 0;
    buffer_check = UINT32_MAX - 100;
    bool ok;
    if (setjmp(failed_read)) {
        ok = false;
    } else {
        if (rd_options() != 0) exit(3);
        ok = true;
    }

    printf("%s\t%d\t", name, with_primary);
    for (uint32_t j = 0; j < length; ++j) printf("%02x", (unsigned)input[j]);
    printf("\t%s\t%" PRIu32 "\t%" PRIu32 "\t%u\t%u\t%u\t%d\t%d\t",
        ok ? "ok" : "broken", buffer_pos, buffer_check,
        (unsigned)saved_player.opts.delay_factor, (unsigned)saved_player.opts.hitpoint_warn,
        (unsigned)saved_player.opts.lazymove_delay, primary.sidebar_mode, alternate.sidebar_mode);
    for (int j = 0; j < OPT_MAX; ++j) putchar(saved_player.opts.opt[j] ? '1' : '0');
    putchar('\n');
}

int main(void)
{
    uint8_t input[256] = {35, 7, 250, SIDEBAR_NONE};
    uint8_t *end;
    quit_aux = observe_quit;
    puts("case\tprimary_present\tinput\tresult\tposition\tchecksum\tdelay\thp_warning\tlazy_delay\tprimary_mode\talternate_mode\toptions");
    for (uint32_t prefix = 0; prefix <= 4; ++prefix) {
        run("header-short", false, input, prefix);
        run("header-short", true, input, prefix);
    }

    end = put_option(input + 4, "show_damage", 255);
    end = put_option(end, "pickup_inven", 0);
    end = put_option(end, "cheat_room", 128);
    end = put_option(end, "cheat_room", 0);
    end = put_option(end, "SHOW_DAMAGE", 0);
    end = put_option(end, "unknown_saved_option", 11);
    end = put_option(end, "birth_levels_persist", 2);
    *end++ = 0;
    *end++ = 0xff;
    run("named-and-cheat", true, input, (uint32_t)(end - input));
    run("named-and-cheat", false, input, (uint32_t)(end - input));

    input[4] = 0;
    const uint8_t modes[] = {SIDEBAR_LEFT, SIDEBAR_TOP, SIDEBAR_NONE, SIDEBAR_MAX, 255};
    for (size_t j = 0; j < sizeof(modes); ++j) {
        input[3] = modes[j];
        run("sidebar-only", true, input, 5);
    }

    input[3] = SIDEBAR_NONE;
    char unknown[66];
    memset(unknown, 'x', sizeof(unknown) - 1);
    unknown[sizeof(unknown) - 1] = '\0';
    end = put_option(input + 4, unknown, 17);
    end = put_option(end, "show_damage", 9);
    *end++ = 0;
    run("long-ignored-name", true, input, (uint32_t)(end - input));

    end = put_option(input + 4, "show_damage", 1);
    memcpy(end, "pickup_inven", 13);
    run("name-short-after-entry", true, input, (uint32_t)(end - input) + 12);
    run("value-short-after-entry", true, input, (uint32_t)(end - input) + 13);
    quit_aux = NULL;
    return 0;
}
