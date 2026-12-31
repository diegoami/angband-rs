#include "angband.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-info.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "player.h"
#include "z-file.h"
#include "z-rand.h"

#include <locale.h>

int main(int argc, char **argv)
{
    static const struct {
        const char *label;
        const char *artifact;
        bool ordinary;
        bool permanent;
    } cases[] = {
        { "strong-slay-and-aim", "'Ringil'", false, false },
        { "permanent-curse", "'Calris'", false, true },
        { "indirect-brand-and-aim", "'Paurnimmen'", true, false },
        { "light-intensity", "of Galadriel", false, false }
    };
    struct player_class *fixture_class;
    size_t i;
    ang_file *file;

    if (argc != 3 || !setlocale(LC_CTYPE, "C.UTF-8")) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    for (fixture_class = classes; fixture_class; fixture_class = fixture_class->next) {
        if (streq(fixture_class->name, "Warrior")) break;
    }
    if (!fixture_class) return 2;
    player->class = fixture_class;
    player->state.speed = 110;
    state_i = 0;
    Rand_value = 0x5a17;
    Rand_state_init(0x5a17);
    Rand_quick = false;
    file = file_open(argv[2], MODE_WRITE, FTYPE_TEXT);
    if (!file) return 3;

    for (i = 0; i < N_ELEMENTS(cases); ++i) {
        int j;
        struct object obj = OBJECT_NULL;
        struct object known = OBJECT_NULL;
        for (j = 1; j < z_info->a_max; ++j) {
            if (a_info[j].name && streq(a_info[j].name, cases[i].artifact)) break;
        }
        if (j == z_info->a_max || !make_fake_artifact(&obj, &a_info[j])) return 4;
        if (cases[i].permanent) {
            int curse = lookup_curse("air swing");
            if (curse <= 0 || !obj.curses || !obj.curses[curse].power) return 5;
            obj.curses[curse].power = 100;
        }
        object_copy(&known, &obj);
        obj.known = &known;
        file_putf(file, "=== %s ===\n", cases[i].label);
        if (cases[i].ordinary) {
            textblock *info = object_info(&obj, OINFO_NONE);
            textblock_to_file(info, file, 0, 80);
            textblock_free(info);
        } else {
            object_info_spoil(file, &obj, 80);
        }
        object_wipe(&known);
        object_wipe(&obj);
    }
    file_putf(file, "next RNG %d\n", randint0(1000000));
    if (!file_close(file)) return 6;
    cleanup_angband();
    return 0;
}
