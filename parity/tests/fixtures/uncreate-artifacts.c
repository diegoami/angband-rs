#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"
#include "obj-pile.h"
#include "obj-util.h"

static void capture(int width, int height, int mode, int initial)
{
    struct chunk *c = cave_new(height, width);
    struct object *objects[6];
    for (size_t i = 0; i < N_ELEMENTS(objects); ++i) {
        objects[i] = object_new();
        if (i > 0) {
            objects[i]->artifact = &a_info[i];
            mark_artifact_created(&a_info[i], (initial & (1 << (i - 1))) != 0);
            mark_artifact_seen(&a_info[i], i % 2 == 0);
            mark_artifact_everseen(&a_info[i], i % 3 != 0);
        }
        list_object(c, objects[i]);
    }
    const struct loc start = loc(0, 0);
    const struct loc opposite = loc(width - 1, height - 1);
    if (mode == 1) {
        square_set_obj(c, start, objects[1]);
    } else if (mode == 2) {
        square_set_obj(c, start, objects[0]);
        objects[0]->next = objects[2];
        objects[2]->prev = objects[0];
    } else if (mode == 3) {
        square_set_obj(c, start, objects[1]);
        square_set_obj(c, opposite, objects[3]);
        objects[3]->next = objects[5];
        objects[5]->prev = objects[3];
    } else if (mode == 4) {
        square_set_obj(c, opposite, objects[4]);
    }

    struct monster *monster = cave_monster(c, 1);
    monster->held_obj = objects[(mode == 2 || mode == 3) ? 4 : 2];

    uncreate_artifacts(c);
    int created = 0, seen = 0, everseen = 0;
    for (int i = 1; i < 6; ++i) {
        created |= is_artifact_created(&a_info[i]) ? 1 << (i - 1) : 0;
        seen |= is_artifact_seen(&a_info[i]) ? 1 << (i - 1) : 0;
        everseen |= is_artifact_everseen(&a_info[i]) ? 1 << (i - 1) : 0;
    }
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\n", width, height, mode,
        initial, created, seen, everseen);

    square_set_obj(c, start, NULL);
    square_set_obj(c, opposite, NULL);
    monster->held_obj = NULL;
    for (size_t i = 0; i < N_ELEMENTS(objects); ++i) {
        delist_object(c, objects[i]);
        object_free(objects[i]);
    }
    cave_free(c);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("width\theight\tmode\tinitial\tcreated\tseen\teverseen");
    const int initial_masks[] = { 0, 5, 15, 31 };
    for (size_t i = 0; i < N_ELEMENTS(initial_masks); ++i) {
        for (int mode = 0; mode < 5; ++mode) {
            capture(2, 4, mode, initial_masks[i]);
            capture(4, 2, mode, initial_masks[i]);
        }
    }
    cleanup_angband();
    return 0;
}
