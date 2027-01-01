/* PINNED_COMMAND_TABLE */

int main(void)
{
    puts("code\thandler\trepeat\tenergy\tauto_repeat");
    for (size_t i = 0; i < N_ELEMENTS(game_cmds); i++) {
        const struct command_info *command = &game_cmds[i];
        printf("%d\t%d\t%d\t%d\t%d\n", command->cmd, command->fn != NULL,
            command->repeat_allowed, command->can_use_energy, command->auto_repeat_n);
    }
    return 0;
}
