#include "angband.h"
#include "cave.h"
#include "cmd-core.h"
#include "game-input.h"
#include "player.h"

static int prompt_calls;
static int prompt_initial;
static int prompt_allows_center;
static int prompt_direction;
static bool prompt_accepted;

static bool prompt(int *direction, bool allow_none)
{
    prompt_calls++;
    prompt_initial = *direction;
    prompt_allows_center = allow_none;
    if (prompt_accepted) *direction = prompt_direction;
    return prompt_accepted;
}

enum argument_form { MISSING, DIRECTION, WRONG_TYPE };

static void record(const char *scenario, enum argument_form form,
    int stored, bool hook, bool accepts, int answer, bool allow_none, int repeats)
{
    struct player_upkeep upkeep = {0};
    struct player actor = { .upkeep = &upkeep };
    player = &actor;
    if (cmdq_push(CMD_TUNNEL)) exit(2);
    struct command *command = cmdq_peek();
    cmdq_flush();
    if (form == DIRECTION) cmd_set_arg_direction(command, "direction", stored);
    if (form == WRONG_TYPE) cmd_set_arg_number(command, "direction", stored);
    cmd_set_repeat(repeats);
    upkeep.redraw = 0;
    prompt_calls = 0;
    prompt_initial = -1;
    prompt_allows_center = -1;
    prompt_direction = answer;
    prompt_accepted = accepts;
    get_rep_dir_hook = hook ? prompt : NULL;
    int direction = 91;
    int result = cmd_get_direction(command, "direction", &direction, allow_none);
    int current = -1;
    int status = cmd_get_arg_direction(command, "direction", &current);
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\n", scenario, result,
        direction, status, current, prompt_calls, prompt_initial, prompt_allows_center,
        cmd_get_nrepeats(), (unsigned)upkeep.redraw);
    cmd_set_repeat(0);
    player = NULL;
}

int main(void)
{
    puts("scenario\tresult\tdirection\targument_result\targument\tprompt_calls\tprompt_initial\tprompt_center\trepeats\tredraw");
    record("stored", DIRECTION, 6, true, true, 4, false, 3);
    record("accepted", MISSING, 0, true, true, 4, false, 3);
    record("center", MISSING, 0, true, true, 5, true, 3);
    record("stored-center", DIRECTION, DIR_NONE, true, true, 8, false, 3);
    record("argument-type", WRONG_TYPE, 2, true, true, 7, false, 3);
    record("declined", MISSING, 0, true, false, 4, true, 3);
    record("declined-idle", MISSING, 0, true, false, 4, false, 0);
    record("hook-absent", MISSING, 0, false, false, 0, false, 3);
    record("stored-center-declined", DIRECTION, DIR_NONE, true, false, 7, false, 3);
    record("stored-out-of-range", DIRECTION, 42, true, true, 4, false, 3);
    cmdq_release();
    return 0;
}
