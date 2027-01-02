#include "angband.h"
#include "ui-prefs.h"

int main(void)
{
    const char *commands[] = {
        "sound:cue:sample",
        "sound:unregistered:synthetic one two",
        "sound:CUE:A:b:c",
        "sound: cue : spaced declaration ",
        "sound:CUE: ",
        "sound:CUE:",
        "sound::sample",
        "sound:CUE",
        "sound:",
        "sound",
        "sounds:CUE:sample",
    };
    puts("command\tstatus");
    for (size_t i = 0; i < N_ELEMENTS(commands); ++i) {
        printf("%s\t%d\n", commands[i], process_pref_file_command(commands[i]));
    }
    return 0;
}
