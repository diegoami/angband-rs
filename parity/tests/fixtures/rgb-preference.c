#include "angband.h"
#include "init.h"
#include "ui-prefs.h"
#include "z-color.h"

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    const char *commands[] = {
        "color:0:1:2:3:4", "color:1:5:255:100:0", "color:31:255:10:20:30",
        "color:1:257:-1:512:-256", "color:0:-257:1024:-512:258",
        "color:32:10:20:30:40", "color:255:10:20:30:40", "color:256:10:20:30:40",
        "color:123456:10:20:30:40", "color:1:10:20:30", "color:1:10:20:bad:40",
        "color:bad:10:20:30:40", "color:16:14:15:16:17",
    };
    puts("command\tresult\tpalette");
    for (size_t i = 0; i < N_ELEMENTS(commands); ++i) {
        errr result = process_pref_file_command(commands[i]);
        printf("%s\t%d\t", commands[i], result);
        for (size_t j = 0; j < MAX_COLORS; ++j) {
            for (size_t k = 0; k < 4; ++k) printf("%02x", (unsigned)angband_color_table[j][k]);
        }
        putchar('\n');
    }
    cleanup_angband();
    return 0;
}
