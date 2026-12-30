/* PINNED_COMMAND_INCLUDES */
#include "cave.h"
#include "init.h"
#include "mon-predicate.h"
#include "monster.h"
#include "z-rand.h"

/* PINNED_COMMAND_QUEUE */

enum handler_action { RECORD, FLUSH, CHANGE_REPEAT, DISABLE_REPEAT };

static void probe_cmdq_flush(void);
static void probe_cmd_set_repeat(int repeats);
static void probe_cmd_disable_repeat(void);

static enum handler_action action;
static int handled, handler_slot, handler_context, handler_code, original_code, marker;
static int handler_repeat, handler_skip, handler_wrk;
static int attacks;
static struct loc attacked_grid;

static void record_command(cmd_code effective, struct command *command)
{
    ++handled;
    handler_slot = (int)(command - cmd_queue);
    handler_context = command->context;
    handler_code = effective;
    original_code = command->code;
    if (cmd_get_arg_number(command, "marker", &marker) != CMD_OK) exit(2);
    handler_repeat = command->nrepeats;
    handler_skip = player->skip_cmd_coercion;
    handler_wrk = player->upkeep->command_wrk;
    if (action == FLUSH) probe_cmdq_flush();
    if (action == CHANGE_REPEAT) probe_cmd_set_repeat(8);
    if (action == DISABLE_REPEAT) probe_cmd_disable_repeat();
}

static void record_walk(struct command *command) { record_command(CMD_WALK, command); }
static void record_open(struct command *command) { record_command(CMD_OPEN, command); }
static void record_go_up(struct command *command) { record_command(CMD_GO_UP, command); }
static void record_choose_name(struct command *command) { record_command(CMD_NAME_CHOICE, command); }
static void record_mon_command(struct command *command) { record_command(CMD_COMMAND_MONSTER, command); }

/* PINNED_COMMAND_POLICY */

static void record_melee(struct player *p, struct loc grid)
{
    if (p != player) exit(2);
    ++attacks;
    attacked_grid = grid;
}

/* PINNED_ADJACENT_ATTACK */
/* PINNED_COMMAND_FUNCTIONS */

struct example {
    const char *label;
    cmd_code code;
    int repeats, background, skip, bloodlust, commanded, confused, target;
    unsigned seed;
    int pending_repeat;
    bool was_repeating;
    enum handler_action action;
};

static void probe(const struct example *example)
{
    static struct monster_race race;
    int16_t timed[TMD_MAX] = { 0 };
    struct player_upkeep upkeep = { .command_wrk = 37, .energy_use = 23, .redraw = 1 };
    struct player p = {
        .grid = { .x = 2, .y = 2 },
        .timed = timed,
        .upkeep = &upkeep,
        .skip_cmd_coercion = example->skip,
    };
    struct loc target = loc(2, 1);
    unsigned next;
    bool popped;

    player = &p;
    timed[TMD_BLOODLUST] = example->bloodlust;
    timed[TMD_COMMAND] = example->commanded;
    timed[TMD_CONFUSED] = example->confused;
    cave = cave_new(5, 5);
    if (example->target) {
        square_set_mon(cave, target, 1);
        cave->monsters[1].race = &race;
        if (example->target == 2) mflag_on(cave->monsters[1].mflag, MFLAG_CAMOUFLAGE);
    }
    messages_init();

    cmd_queue[0] = (struct command) {
        .code = example->code,
        .nrepeats = example->repeats,
        .background_command = example->background,
    };
    cmd_set_arg_number(&cmd_queue[0], "marker", 614);
    cmd_queue[1] = (struct command) {
        .context = CTX_DEATH,
        .code = CMD_HELP,
        .nrepeats = example->pending_repeat,
    };
    cmd_head = 2;
    cmd_tail = example->was_repeating ? 1 : 0;
    repeating = example->was_repeating;
    last_command_idx = -1;
    repeat_prev_allowed = false;
    action = example->action;
    handled = attacks = 0;
    handler_slot = handler_context = handler_code = original_code = marker = -1;
    handler_repeat = handler_skip = handler_wrk = -1;
    attacked_grid = loc(-1, -1);
    Rand_value = example->seed;

    popped = probe_cmdq_pop(CTX_STORE);
    next = randint0(100000);
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%d\t%d\t%d",
        example->label, example->code, example->repeats, example->background,
        example->skip, example->bloodlust, example->commanded, example->confused,
        example->target, example->seed, example->pending_repeat,
        example->was_repeating, example->action);
    printf("\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d",
        popped, handled, handler_slot, handler_context, handler_code, original_code, marker,
        handler_repeat, handler_skip, handler_wrk, cmd_tail, last_command_idx,
        cmd_queue[0].context, cmd_queue[0].nrepeats, cmd_queue[1].context,
        cmd_queue[1].nrepeats, probe_cmd_get_nrepeats());
    printf("\t%d\t%d\t%d\t%d\t%u\t%d\t%d\t%d\t%d\t%u\t%s\t%u\n",
        repeating, repeat_prev_allowed, upkeep.command_wrk, p.skip_cmd_coercion,
        upkeep.redraw, upkeep.energy_use, attacks, attacked_grid.x, attacked_grid.y,
        messages_num(), messages_num() ? message_str(0) : "-", next);

    messages_free();
    cave_free(cave);
    cave = NULL;
    player = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 12, .move_energy = 83 };
    static const struct example examples[] = {
        { "unknown",             CMD_NULL,        4, 0, 0,   0, 0, 0, 0,     7, 0, true,  RECORD },
        { "no-handler",          CMD_LOADFILE,    4, 2, 1, 200, 0, 0, 1,     7, 0, true,  RECORD },
        { "no-energy",           CMD_NAME_CHOICE, 4, 2, 1, 200, 0, 0, 1,     7, 0, true,  RECORD },
        { "no-repeat",           CMD_GO_UP,       4, 0, 0,   0, 0, 0, 0,     7, 0, true,  RECORD },
        { "last-repeat",         CMD_WALK,        1, 0, 0,   0, 0, 0, 0,    17, 0, true,  RECORD },
        { "automatic",           CMD_OPEN,        0, 0, 0,   0, 0, 0, 0,    17, 0, false, RECORD },
        { "handler-repeat",      CMD_OPEN,        3, 0, 0,   0, 0, 0, 0,    17, 0, true,  CHANGE_REPEAT },
        { "disable-user-repeat", CMD_WALK,        3, 0, 0,   0, 0, 0, 0,    17, 0, true,  DISABLE_REPEAT },
        { "flush-same-count",    CMD_WALK,        3, 0, 0,   0, 0, 0, 0,    17, 3, true,  FLUSH },
        { "flush-other-count",   CMD_WALK,        3, 0, 0,   0, 0, 0, 0,    17, 4, true,  FLUSH },
        { "flush-zero-original", CMD_WALK,        0, 0, 0,   0, 0, 0, 0,    17, 0, false, FLUSH },
        { "quiet",               CMD_WALK,        2, 2, 0, 200, 0, 0, 1,    47, 0, false, RECORD },
        { "quiet-promotes-skip", CMD_WALK,        2, 2, 1, 200, 0, 0, 1,    47, 0, false, RECORD },
        { "quiet-keeps-skip",    CMD_WALK,        2, 3, 2, 200, 0, 0, 1,    47, 0, false, RECORD },
        { "foreground-skips",    CMD_WALK,        2, 0, 1, 200, 0, 0, 1,    47, 0, false, RECORD },
        { "background-skips",    CMD_WALK,        2, 1, 2, 200, 0, 0, 1,    47, 0, false, RECORD },
        { "roll-misses",         CMD_WALK,        2, 0, 0,   1, 0, 0, 1, 12345, 0, false, RECORD },
        { "roll-hits",           CMD_WALK,        2, 0, 0,   1, 0, 0, 1,     0, 0, false, RECORD },
        { "attack-auto-repeat",  CMD_OPEN,        0, 0, 0, 200, 0, 0, 1,    47, 0, false, RECORD },
        { "attack-keeps-repeat", CMD_WALK,        2, 1, 0, 200, 0, 0, 1,    47, 0, true,  RECORD },
        { "attack-empty",        CMD_WALK,        2, 0, 0, 200, 0, 0, 0,    47, 0, true,  RECORD },
        { "attack-camouflaged",  CMD_WALK,        2, 0, 0, 200, 0, 0, 2,    47, 0, true,  RECORD },
        { "attack-confused",     CMD_WALK,        2, 0, 0, 200, 0, 1, 1,    47, 0, true,  RECORD },
        { "commanded-monster",   CMD_OPEN,        4, 0, 0,   0, 1, 0, 0,     7, 0, true,  RECORD },
        { "commanded-unknown",   CMD_NULL,        4, 0, 0, 200, 1, 0, 0,     7, 0, true,  RECORD },
    };
    size_t i;

    z_info = &constants;
    Rand_quick = true;
    puts("case\tcode\trepeats\tbackground\tskip\tbloodlust\tcommanded\tconfused"
        "\ttarget\tseed\tpending_repeat\twas_repeating\taction\tpopped\thandled\thandler_slot"
        "\thandler_context\thandler_code\toriginal_code\tmarker\thandler_repeat\thandler_skip\thandler_wrk"
        "\ttail\tprevious\toriginal_context\toriginal_repeats\tpending_context\tpending_repeats"
        "\trelative_repeats\trepeating\trepeat_prev_allowed\tcommand_wrk\tskip_after\tredraw"
        "\tenergy\tattacks\tattack_x\tattack_y\tmessages\tmessage\tnext_rng");
    for (i = 0; i < N_ELEMENTS(examples); ++i) probe(&examples[i]);
    return 0;
}
