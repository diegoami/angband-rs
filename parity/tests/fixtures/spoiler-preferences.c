#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "obj-util.h"
#include "player.h"
#include "ui-prefs.h"
#include "z-file.h"

static bool write_preferences(const char *name, void (*dump)(ang_file *))
{
    char path[1024];
    ang_file *file;
    path_build(path, sizeof(path), ANGBAND_DIR_USER, name);
    file = file_open(path, MODE_WRITE, FTYPE_TEXT);
    if (!file) return false;
    dump(file);
    return file_close(file);
}

static bool apply_preferences(const char *path)
{
    char line[1024];
    FILE *input = fopen(path, "r");
    bool ok = true;
    if (!input) return false;
    while (fgets(line, sizeof(line), input)) {
        line[strcspn(line, "\r\n")] = '\0';
        if (process_pref_file_command(line)) {
            ok = false;
            break;
        }
    }
    if (ferror(input)) ok = false;
    return fclose(input) == 0 && ok;
}

int main(int argc, char **argv)
{
    struct player_class *fixture_class;
    bool ok;
    if (argc != 3) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;
    init_angband();
    for (fixture_class = classes; fixture_class; fixture_class = fixture_class->next) {
        if (streq(fixture_class->name, "Warrior")) break;
    }
    if (!fixture_class) return 3;
    player->class = fixture_class;
    state_i = 0;
    Rand_value = 0x5a17;
    Rand_state_init(0x5a17);
    Rand_quick = false;
    seed_flavor = 0x5eed;
    flavor_init();
    flavor_set_all_aware();
    seed_randart = 0;
    textui_prefs_init();

    ok = write_preferences("flavors.prf", dump_flavors)
        && write_preferences("terrain.prf", dump_features)
        && apply_preferences(argv[2])
        && write_preferences("changed-flavors.prf", dump_flavors)
        && write_preferences("changed-terrain.prf", dump_features);
    textui_prefs_free();
    cleanup_angband();
    return ok ? 0 : 4;
}
