#include "angband.h"
#include "cmd-core.h"
#include "player.h"
#include "player-birth.h"
#include "z-virt.h"

static void emit_hex(const char *text, size_t length)
{
    if (!text) {
        putchar('-');
        return;
    }
    if (length == 0) {
        putchar('=');
        return;
    }
    for (size_t i = 0; i < length; ++i) printf("%02x", (unsigned char)text[i]);
}

int main(void)
{
    const struct {
        const char *name;
        const char *text;
        bool history;
    } cases[] = {
        { "ordinary-name", "Mira Vale", false },
        { "empty-name", "", false },
        { "name-limit", "0123456789012345678901234567890", false },
        { "long-name", "012345678901234567890123456789012345678901234567890123456789", false },
        { "utf8-name", "Ma\xc3\xaf" "a", false },
        { "split-utf8-name", "012345678901234567890123456789" "\xc3\xa9", false },
        { "byte-name", "A\xff" "B", false },
        { "byte-history", "A\xff" "B", true },
        { "ordinary-history", "Kept a lantern.\nCrossed the river.", true },
        { "empty-history", "", true },
        { "null-history", NULL, true },
        { "utf8-history", "Learned from Ma\xc3\xaf" "a.", true },
        { "long-history", "Traveled east with a lantern, a spare flask, and a map. "
            "Traveled east with a lantern, a spare flask, and a map. "
            "Traveled east with a lantern, a spare flask, and a map.", true },
    };

    puts("case\tcommand\tinput\tname\thistory");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        struct player subject = { 0 };
        memset(subject.full_name, 0xa5, sizeof(subject.full_name));
        my_strcpy(subject.full_name, "Original", sizeof(subject.full_name));
        subject.history = string_make("Previous history");
        player = &subject;

        struct command command = { 0 };
        command.code = cases[i].history ? CMD_HISTORY_CHOICE : CMD_NAME_CHOICE;
        const char *arg = cases[i].history ? "history" : "name";
        cmd_set_arg_string(&command, arg, cases[i].text);
        if (cases[i].history) do_cmd_choose_history(&command);
        else do_cmd_choose_name(&command);

        const char *owned_text = NULL;
        if (cmd_get_arg_string(&command, arg, &owned_text) != CMD_OK) return 2;
        string_free((char *)owned_text);

        printf("%s\t%s\t", cases[i].name, arg);
        emit_hex(cases[i].text, cases[i].text ? strlen(cases[i].text) : 0);
        putchar('\t');
        emit_hex(subject.full_name, sizeof(subject.full_name));
        putchar('\t');
        emit_hex(subject.history, subject.history ? strlen(subject.history) : 0);
        putchar('\n');
        string_free(subject.history);
    }
    player = NULL;
    return 0;
}
