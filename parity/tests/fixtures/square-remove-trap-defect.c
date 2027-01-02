#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "player.h"
#include "player-birth.h"
#include "trap.h"

static struct trap *prepend(struct chunk *chunk, struct loc grid, int value)
{
    const int x = grid.x, y = grid.y;
    struct trap *trap = mem_zalloc(sizeof(*trap));
    trap->grid = grid;
    trap->t_idx = value;
    trap->next = chunk->squares[y][x].trap;
    chunk->squares[y][x].trap = trap;
    sqinfo_on(chunk->squares[y][x].info, SQUARE_TRAP);
    return trap;
}

int main(int argc, char **argv)
{
    if (argc != 3) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    cave = cave_new(3, 3);
    const struct loc grid = loc(1, 1);
    struct trap *target = NULL;
    int mode = atoi(argv[2]);
    if (mode == 1) target = prepend(cave, grid, 1);
    if (mode >= 2) {
        struct trap *tail = prepend(cave, grid, 3);
        if (mode == 4) target = prepend(cave, grid, 2);
        struct trap *head = prepend(cave, grid, 1);
        if (mode == 2) target = head;
        if (mode == 3) target = tail;
    }
    bool removed = square_remove_trap(cave, grid, target, false);
    printf("%d\t%d\t%d\t", mode, removed, sqinfo_has(square(cave, grid)->info, SQUARE_TRAP));
    const struct trap *head = square(cave, grid)->trap;
    if (!head) putchar('-');
    for (const struct trap *next = head; next; next = next->next) {
        printf("%d", next->t_idx);
        if (next->next) putchar(',');
    }
    putchar('\n');
    cleanup_angband();
    return 0;
}
