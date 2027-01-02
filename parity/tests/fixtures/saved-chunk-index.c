#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"

static void show_lookup(const char *name)
{
    const struct chunk *found = chunk_find_name(name);
    printf("find\t%s\t%d\n", name, found ? found->depth : 0);
}

static void show_removal(const char *name)
{
    printf("remove\t%s\t%d\n", name, chunk_list_remove(name));
}

static void capture_index(void)
{
    const char *names[] = { "Town", "A", "B", "Town", "C", "D", "E", "F", "G", "H", "Town", "J" };
    struct chunk *chunks[N_ELEMENTS(names)];
    for (size_t i = 0; i < N_ELEMENTS(names); ++i) {
        chunks[i] = cave_new(1, 1);
        chunks[i]->name = string_make(names[i]);
        chunks[i]->depth = i + 1;
        chunk_list_add(chunks[i]);
    }
    show_lookup("J");
    show_lookup("town");
    show_lookup("Town");
    show_removal("Town");
    printf("retained\t%d\n", chunks[0]->depth);
    show_lookup("Town");
    show_removal("E");
    show_lookup("E");
    show_removal("Town");
    show_lookup("Town");
    show_removal("Town");
    show_lookup("Town");
    show_removal("Town");
    show_lookup("J");
    for (size_t i = 0; i < N_ELEMENTS(names); ++i) cave_free(chunks[i]);
    mem_free(chunk_list);
    chunk_list = NULL;
    chunk_list_max = 0;
}

static void capture_write(int index, int height, int width)
{
    turn = 10 + index;
    struct chunk *source = cave_new(height, width);
    source->depth = 8;
    source->name = string_make("Source");
    source->good_item = true;
    source->feat_count[1] = 9;
    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            struct square *sq = &source->squares[y][x];
            int cell = x + y * width + index;
            sq->feat = 1 + (cell % 20);
            for (size_t j = 0; j < SQUARE_SIZE; ++j) sq->info[j] = (65 + cell + 7 * j) % 251;
            sq->light = 2;
            sq->mon = -1;
        }
    }
    turn = 20 + index;
    struct chunk *saved = chunk_write(source);
    printf("write\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", index, saved->height, saved->width,
        saved->turn, saved->depth, saved->name != NULL, saved->good_item);
    printf("count\t%d\n", saved->feat_count[1]);
    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            const struct square *sq = square(saved, loc(x, y));
            printf("square\t%d\t%d\t%u\t", x, y, (unsigned)sq->feat);
            for (size_t j = 0; j < SQUARE_SIZE; ++j) printf("%02x", (unsigned)sq->info[j]);
            printf("\t%d\t%d\n", sq->light, sq->mon);
        }
    }
    cave_free(saved);
    cave_free(source);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    capture_index();
    capture_write(0, 1, 1);
    capture_write(1, 3, 5);
    capture_write(2, 5, 4);
    cleanup_angband();
    return 0;
}
