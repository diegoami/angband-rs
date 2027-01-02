#undef NDEBUG

#include "angband.h"
#include "cave.h"
#include "obj-pile.h"
#include "player.h"
#include "trap.h"

static uintptr_t nodes[2][8];
static uintptr_t chunk_address;
static bool chunk_released;

static void record_free(void *allocation)
{
    if (allocation) {
        uintptr_t address = (uintptr_t)allocation;
        for (size_t x = 0; x < N_ELEMENTS(nodes); ++x) {
            for (size_t i = 0; i < N_ELEMENTS(nodes[x]); ++i) {
                if (nodes[x][i] == address) nodes[x][i] = 0;
            }
        }
        if (address == chunk_address) chunk_released = true;
    }
    mem_free(allocation);
}

#define mem_free record_free
#define square_free_trap probe_square_free_trap
#define cave_connectors_free probe_cave_connectors_free
#define cave_free probe_cave_free
/* CAPTURED_TRAP_C */
/* CAPTURED_CAVE_C */
#undef cave_free
#undef cave_connectors_free
#undef square_free_trap
#undef mem_free

static void capture(int left, int right, int route)
{
    struct chunk *chunk = mem_zalloc(sizeof(*chunk));
    chunk->height = 1;
    chunk->width = 2;
    chunk->squares = mem_zalloc(sizeof(*chunk->squares));
    chunk->squares[0] = mem_zalloc(2 * sizeof(*chunk->squares[0]));
    chunk->noise.grids = mem_zalloc(sizeof(*chunk->noise.grids));
    chunk->scent.grids = mem_zalloc(sizeof(*chunk->scent.grids));
    const int lengths[] = { left, right };
    memset(nodes, 0, sizeof(nodes));
    for (int x = 0; x < 2; ++x) {
        struct square *tile = &chunk->squares[0][x];
        for (int i = 0; i < lengths[x]; ++i) {
            struct trap *trap = mem_zalloc(sizeof(*trap));
            nodes[x][i] = (uintptr_t)trap;
            trap->next = tile->trap;
            tile->trap = trap;
        }
    }
    chunk_address = (uintptr_t)chunk;
    chunk_released = false;
    if (route < 2) {
        probe_square_free_trap(chunk, loc(route, 0));
        chunk->squares[0][route].trap = NULL;
    } else {
        probe_cave_free(chunk);
    }

    int remaining[] = { 0, 0 };
    for (size_t x = 0; x < N_ELEMENTS(nodes); ++x) {
        for (size_t i = 0; i < N_ELEMENTS(nodes[x]); ++i) {
            if (nodes[x][i]) ++remaining[x];
        }
    }
    printf("%d\t%d\t%d\t%d\t%d\t%d\n", left, right, route, remaining[0], remaining[1], chunk_released);
    if (!chunk_released) probe_cave_free(chunk);
}

int main(void)
{
    const int lengths[][2] = { { 0, 0 }, { 0, 4 }, { 1, 3 }, { 6, 2 } };
    puts("left\tright\troute\tleft_remaining\tright_remaining\tchunk_released");
    for (size_t i = 0; i < N_ELEMENTS(lengths); ++i) {
        for (int route = 0; route <= 2; ++route) {
            capture(lengths[i][0], lengths[i][1], route);
        }
    }
    return 0;
}
