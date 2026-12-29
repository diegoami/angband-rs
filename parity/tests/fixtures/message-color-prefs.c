#include "angband.h"
#include "init.h"
#include "message.h"
#include "ui-prefs.h"

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    const char *lines[] = {
        "message:HIT:r", "message:miss:L", "message:0:Light Red",
        "message:hit:Violet", "message:miss:WHITE", "message:hit:not-a-color",
        "message:0:!", "message:miss:G", "message:not-a-message:r",
        "message:153:b", "message:7:b", "message:-1:b", "message:hit:\x80",
        "message:MISS:sLaTe", "message:0:d", "message:HIT:D",
        "message:hit:", "message:hit", "message::r", "message:0:Deep Light Blue",
        "message:7:Off White", "message:miss:g", "message:hit:o",
    };
    puts("command_hex\tresult\thit\tmiss\tgeneric\tseven");
    for (size_t i = 0; i < N_ELEMENTS(lines); ++i) {
        errr result = process_pref_file_command(lines[i]);
        for (const char *p = lines[i]; *p; ++p) printf("%02x", (unsigned char)*p);
        printf("\t%d\t%u\t%u\t%u\t%u\n", result, message_type_color(MSG_HIT),
            message_type_color(MSG_MISS), message_type_color(0), message_type_color(7));
    }
    cleanup_angband();
    return 0;
}
