#include "angband.h"
#include "cmd-core.h"
#include "init.h"

extern int last_command_idx;

static const struct command *first_slot;

static const struct command *insert(cmd_code code, int background, int marker)
{
    struct command command = { .code = code, .background_command = background };
    cmd_set_arg_number(&command, "marker", marker);
    if (cmdq_push_copy(&command)) exit(2);
    return cmdq_peek();
}

static void record(const char *step, bool popped, const struct command *command)
{
    printf("%s\t%d\t%d", step, popped, last_command_idx);
    if (command) {
        printf("\t%d\t%d\t%d\t%d",
            (int)(command - first_slot), command->context, command->code,
            command->arg[0].data.number);
    }
    putchar('\n');
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("step\tpopped\tprevious\tslot\tcontext\tcode\tmarker");
    record("empty", cmdq_pop(CTX_GAME), NULL);

    first_slot = insert(CMD_LOADFILE, 0, 10);
    const struct command *background = insert(CMD_HELP, 1, 20);
    const struct command *quiet_background = insert(CMD_NEWGAME, 2, 30);

    record("foreground", cmdq_pop(CTX_BIRTH), first_slot);
    record("background", cmdq_pop(CTX_STORE), background);
    cmd_set_repeat(2);
    record("repeat", cmdq_pop(CTX_GAME), background);
    record("next-after-repeat", cmdq_pop(CTX_DEATH), quiet_background);
    record("empty-after-repeat", cmdq_pop(CTX_GAME), NULL);

    /* A full pending queue starting at slot three wraps through slot zero. */
    const struct command *pending[19];
    for (int i = 0; i < 19; ++i) {
        pending[i] = insert(i % 2 ? CMD_HELP : CMD_NEWGAME, i % 3, 100 + i);
    }
    for (int i = 0; i < 6; ++i) {
        char label[32];
        snprintf(label, sizeof(label), "pop-%02d", i);
        record(label, cmdq_pop(CTX_BIRTH), pending[i]);
    }
    cmdq_execute(CTX_STORE);
    for (int i = 6; i < 19; ++i) {
        char label[32];
        snprintf(label, sizeof(label), "drain-%02d", i);
        record(label, true, pending[i]);
    }
    record("empty-after-drain", cmdq_pop(CTX_GAME), NULL);
    cleanup_angband();
    return 0;
}
