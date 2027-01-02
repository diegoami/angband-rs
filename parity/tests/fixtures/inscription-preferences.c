#include "angband.h"
#include "init.h"
#include "message.h"
#include "object.h"
#include "obj-util.h"
#include "ui-prefs.h"

static const char *LINES[] = {
    "inscribe:potion:Cure Light Wounds:@q1",
    "inscribe:scroll:Phase Door:!r and more: colons",
    "inscribe:nothing:Phase Door:x",
    "inscribe:potion:No Such Potion:x",
    "?:[EQU $SYS nobody]",
    "inscribe:potion:Speed:bypassed",
    "?:1",
    "inscribe:potion:Cure Light Wounds:@q2",
};

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    messages_init();

    char path[1024];
    path_build(path, sizeof(path), argv[1], "inscribe.prf");
    ang_file *f = file_open(path, MODE_WRITE, FTYPE_TEXT);
    if (!f) return 2;
    for (size_t i = 0; i < N_ELEMENTS(LINES); ++i) file_putf(f, "%s\n", LINES[i]);
    file_close(f);

    /* The user directory is the probe's own; read the file from it. */
    ANGBAND_DIR_USER = string_make(argv[1]);
    ANGBAND_DIR_CUSTOMIZE = string_make(argv[1]);
    bool ok = process_pref_file("inscribe.prf", false, false);

    printf("%d\n", ok);
    for (int i = 0; i < z_info->k_max; ++i)
        if (k_info[i].note_aware || k_info[i].note_unaware)
            printf("%d\t%s\t%s\n", i,
                k_info[i].note_aware ? quark_str(k_info[i].note_aware) : "-",
                k_info[i].note_unaware ? quark_str(k_info[i].note_unaware) : "-");
    for (uint16_t i = 0; i < messages_num(); ++i) {
        const char *text = message_str(i);
        const char *line = strstr(text, " line ");
        printf("m\t%s\n", line ? line : text);
    }
    return 0;
}
