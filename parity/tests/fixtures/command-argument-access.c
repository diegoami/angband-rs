#include "angband.h"
#include "cmd-core.h"

static void query(const char *scenario, struct command *command, const char *name)
{
    int choice = 91, direction = 92, number = 93;
    const char *string = "unchanged";
    int choice_status = cmd_get_arg_choice(command, name, &choice);
    int direction_status = cmd_get_arg_direction(command, name, &direction);
    int number_status = cmd_get_arg_number(command, name, &number);
    int string_status = cmd_get_arg_string(command, name, &string);
    printf("%s\t[%s]\t%d:%d\t%d:%d\t%d:%d\t%d:%s%s%s\n", scenario, name,
        choice_status, choice, direction_status, direction, number_status, number,
        string_status, string ? "[" : "", string ? string : "null", string ? "]" : "");
}

int main(void)
{
    puts("scenario\tname\tchoice\tdirection\tnumber\tstring");
    struct command empty = { 0 };
    query("empty", &empty, "missing");
    query("empty", &empty, "");

    if (cmdq_push(CMD_DROP)) return 1;
    struct command *stored = cmdq_peek();
    char text[] = "copied";
    cmd_set_arg_choice(stored, "pick", -2);
    cmd_set_arg_direction(stored, "dir", INT_MAX);
    cmd_set_arg_number(stored, "count", INT_MIN);
    cmd_set_arg_string(stored, "text", text);
    text[0] = 'x';
    const char *const names[] = { "pick", "dir", "count", "text", "Pick", "" };
    for (size_t i = 0; i < N_ELEMENTS(names); ++i) query("stored", stored, names[i]);

    struct command copy = { 0 };
    cmd_copy(&copy, stored);
    cmd_set_arg_choice(stored, "text", 26);
    query("replaced", stored, "text");
    query("copied", &copy, "text");
    query("copied", &copy, "pick");
    cmd_set_arg_string(stored, "text", NULL);
    query("null", stored, "text");
    cmd_set_arg_string(stored, "text", "");
    query("empty_string", stored, "text");

    struct command truncated = { 0 };
    cmd_set_arg_choice(&truncated, "abcdefghijklmnopqrs-tail", 24);
    cmd_set_arg_choice(&truncated, "abcdefghijklmnopqrs-tail", 45);
    query("truncated", &truncated, "abcdefghijklmnopqrs-tail");
    query("truncated", &truncated, "abcdefghijklmnopqrs");

    cmd_release(&copy);
    cmdq_release();
    return 0;
}
