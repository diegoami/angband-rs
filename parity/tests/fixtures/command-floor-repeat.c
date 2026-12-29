#include "angband.h"
#include "cmd-core.h"
#include "init.h"
#include "object.h"
#include "player.h"

static int repeat_result(int mode)
{
    struct object carried = { 0 };
    struct object floor_x = { .grid = { .x = 2, .y = 0 } };
    struct object floor_y = { .grid = { .x = 0, .y = 1 } };
    if (cmdq_push(CMD_NEWGAME)) abort();
    struct command *command = cmdq_peek();
    if (mode == 1) cmd_set_arg_item(command, "item", &carried);
    if (mode == 2 || mode == 5) cmd_set_arg_item(command, "item", &floor_y);
    if (mode == 3) {
        cmd_set_arg_item(command, "item", &carried);
        cmd_set_arg_item(command, "target", &floor_x);
    }
    if (mode == 4) cmd_set_arg_item(command, "item", NULL);
    if (mode == 7) {
        cmd_set_arg_number(command, "item", 8);
        cmd_set_arg_item(command, "target", &floor_x);
    }
    if (!cmdq_pop(CTX_INIT)) abort();
    if (mode == 5) cmd_disable_repeat();
    if (mode == 6) {
        struct command empty = { .code = CMD_NULL };
        cmd_set_arg_item(&empty, "item", &floor_x);
        if (cmdq_push_copy(&empty)) abort();
    }
    cmd_disable_repeat_floor_item();
    int result = cmdq_push(CMD_REPEAT);
    cmdq_flush();
    return result;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("step\tmode\trepeat_result");
    for (int step = 0; step < 48; ++step) {
        int mode = step % 8;
        printf("%d\t%d\t%d\n", step, mode, repeat_result(mode));
    }
    cleanup_angband();
    return 0;
}
