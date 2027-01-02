#include "angband.h"
#include "cmd-core.h"

static void print_command(const struct command *command)
{
    printf("%d,%d,%d,%d", command->context, command->code, command->nrepeats, command->background_command);
    for (size_t i = 0; i < CMD_MAX_ARGS; ++i) {
        const struct cmd_arg *arg = &command->arg[i];
        if (arg->type == arg_STRING) printf(",%s:%s", arg->name, arg->data.string);
        if (arg->type == arg_NUMBER) printf(",%s:%d", arg->name, arg->data.number);
    }
}

int main(void)
{
    puts("query\tvalue\tresult");
    for (int code = -1; code <= CMD_COMMAND_MONSTER + 1; ++code) {
        cmdq_flush();
        int result = cmdq_push_repeat(code, (code % 9) - 4);
        const char *verb = cmd_verb(code);
        printf("code\t%d\t%d,%s", code, result, verb ? verb : "-");
        if (!result) {
            putchar(',');
            print_command(cmdq_peek());
        }
        putchar('\n');
    }
    cmdq_flush();
    for (int i = 0; i < 25; ++i) {
        int result = cmdq_push(CMD_DROP);
        printf("full\t%d\t%d,", i, result);
        print_command(cmdq_peek());
        putchar('\n');
    }
    for (int i = 0; i < 3; ++i) {
        struct command source = { .context = CTX_STORE, .code = CMD_DROP, .nrepeats = -7, .background_command = 1 };
        struct command dest = {0};
        cmd_set_arg_string(&source, "label", i == 0 ? "" : "Lantern");
        cmd_set_arg_number(&source, "count", i);
        cmd_copy(&dest, &source);
        cmd_set_arg_string(&source, "label", "changed");
        printf("copy\t%d\t", i);
        print_command(&dest);
        putchar('\n');
        cmd_release(&source);
        cmd_release(&dest);
        printf("release\t%d\t", i);
        print_command(&dest);
        printf(",%d,%d\n", dest.arg[0].type, dest.arg[1].type);
    }
    cmdq_release();
    return 0;
}
