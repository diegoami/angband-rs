#include "angband.h"
#include "cave.h"
#include "init.h"
#include "object.h"
#include "trap.h"
#include "z-file.h"

/* PINNED_TELEPORT_DESTINATION */

static const struct destination_case {
    const char *name;
    int feat;
    int16_t occupant;
    bool object;
    const char *first_trap;
    const char *second_trap;
    bool reveal;
    int square_flag;
} cases[] = {
    { .name = "floor", .feat = FEAT_FLOOR },
    { .name = "object", .feat = FEAT_FLOOR, .object = true },
    { .name = "player occupied", .feat = FEAT_FLOOR, .occupant = -1 },
    { .name = "monster occupied", .feat = FEAT_FLOOR, .occupant = 1 },
    { .name = "granite", .feat = FEAT_GRANITE },
    { .name = "closed door", .feat = FEAT_CLOSED },
    { .name = "open door", .feat = FEAT_OPEN },
    { .name = "broken door", .feat = FEAT_BROKEN },
    { .name = "rubble", .feat = FEAT_RUBBLE },
    { .name = "passable rubble", .feat = FEAT_PASS_RUBBLE },
    { .name = "up stairs", .feat = FEAT_LESS },
    { .name = "down stairs", .feat = FEAT_MORE },
    { .name = "magma with buried ore", .feat = FEAT_MAGMA_K },
    { .name = "lava", .feat = FEAT_LAVA },
    { .name = "shop", .feat = FEAT_STORE_GENERAL },
    { .name = "home", .feat = FEAT_HOME },
    { .name = "vault floor", .feat = FEAT_FLOOR, .square_flag = SQUARE_VAULT },
    { .name = "no-teleport floor", .feat = FEAT_FLOOR, .square_flag = SQUARE_NO_TELEPORT },
    { .name = "hidden player trap", .feat = FEAT_FLOOR, .first_trap = "trap door" },
    { .name = "visible player trap", .feat = FEAT_FLOOR, .first_trap = "trap door", .reveal = true },
    { .name = "ward", .feat = FEAT_FLOOR, .first_trap = "glyph of warding" },
    { .name = "web", .feat = FEAT_FLOOR, .first_trap = "web" },
    { .name = "decoy", .feat = FEAT_FLOOR, .first_trap = "decoy" },
    { .name = "decoy then web", .feat = FEAT_FLOOR, .first_trap = "decoy", .second_trap = "web" },
    { .name = "ward then player trap", .feat = FEAT_FLOOR, .first_trap = "glyph of warding", .second_trap = "trap door" },
};

static void attach_trap(struct square *cell, struct trap *trap, struct loc grid,
        const char *description, bool reveal)
{
    struct trap_kind *kind = lookup_trap(description);
    if (!kind) abort();
    trap->t_idx = (uint8_t)kind->tidx;
    trap->kind = kind;
    trap->grid = grid;
    trf_copy(trap->flags, kind->flags);
    if (reveal) trf_on(trap->flags, TRF_VISIBLE);
    trap->next = cell->trap;
    cell->trap = trap;
    sqinfo_on(cell->info, SQUARE_TRAP);
}

static void capture_case(const struct destination_case *test)
{
    struct loc grid = loc(0, 0);
    bitflag info[SQUARE_SIZE] = { 0 };
    struct object object = { .oidx = 1, .grid = grid };
    struct square cell = {
        .feat = (uint8_t)test->feat,
        .info = info,
        .mon = test->occupant,
        .obj = test->object ? &object : NULL,
    };
    struct square *rows[] = { &cell };
    struct chunk room = { .height = 1, .width = 1, .squares = rows };
    struct trap first = { 0 };
    struct trap second = { 0 };
    if (test->second_trap) attach_trap(&cell, &second, grid, test->second_trap, false);
    if (test->first_trap) attach_trap(&cell, &first, grid, test->first_trap, test->reveal);
    if (test->square_flag) sqinfo_on(info, test->square_flag);
    printf("%s\t%d\t%d\t%d\t%s\t%s\t%d\t%d\t%d\t%d\n",
        test->name, test->feat, test->occupant, test->object,
        test->first_trap ? test->first_trap : "-", test->second_trap ? test->second_trap : "-",
        test->reveal, test->square_flag,
        has_teleport_destination_prereqs(&room, grid, true),
        has_teleport_destination_prereqs(&room, grid, false));
}

int main(int argc, char **argv)
{
    if (argc != 2) return 2;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER) || !init_angband()) return 2;
    puts("case\tfeature\toccupant\tobject\tfirst trap\tsecond trap\treveal\tsquare flag\tplayer\tmonster");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) capture_case(&cases[i]);
    cleanup_angband();
    return 0;
}
