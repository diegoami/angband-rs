#include "angband.h"
#include "game-world.h"
#include "init.h"

static void observe(const char *world_name, int depth)
{
    const struct level *entry = level_by_depth(depth);
    printf("%s\t%d\t%s\t%s\t%s\n", world_name, depth,
        entry && entry->name ? entry->name : "-",
        entry && entry->up ? entry->up : "-",
        entry && entry->down ? entry->down : "-");
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("world\tdepth\tname\tup\tdown");
    for (int depth = -2; depth <= z_info->max_depth + 2; ++depth) {
        observe("stock", depth);
    }
    struct level *stock = world;
    struct level last = { .depth = 8, .name = "last" };
    struct level repeated = { .depth = 12, .name = "second", .down = "last", .next = &last };
    struct level first = { .depth = 12, .name = "first", .up = "side", .next = &repeated };
    struct level side = { .depth = -4, .name = "side", .next = &first };
    world = &side;
    for (int depth = -5; depth <= 13; ++depth) observe("mixed", depth);
    world = NULL;
    observe("empty", 0);
    world = stock;
    cleanup_angband();
    return 0;
}
