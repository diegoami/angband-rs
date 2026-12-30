#include "angband.h"
#include "cave.h"
#include "effect-handler.h"
#include "game-event.h"
#include "message.h"
#include "player.h"
#include "source.h"
#include "z-rand.h"
#include <inttypes.h>

#define SIDE 7
#define FLOOR 1
#define VEIN 2
#define GOLD_MAGMA 3
#define GOLD_QUARTZ 4

static struct loc changes[SIDE * SIDE];
static size_t change_count;

static void observe_map(game_event_type event, game_event_data *data, void *user)
{
    changes[change_count++] = data->point;
}

static void run_case(const char *scenario, struct source origin, bool aware,
    bool ident, struct loc center, int width, int height, bool treasures)
{
    struct feature terrain[5] = { {0} };
    struct square live_cells[SIDE][SIDE] = { { {0} } };
    struct square known_cells[SIDE][SIDE] = { { {0} } };
    struct square *live_rows[SIDE], *known_rows[SIDE];
    struct chunk live = {0}, known = {0};
    struct player owner = {0};
    struct player_upkeep upkeep = {0};
    effect_handler_context_t invocation = {
        .origin = origin, .aware = aware, .x = width, .y = height, .ident = ident
    };
    int x, y, next;
    uint32_t rng;
    bool result;
    size_t i;

    for (y = 0; y < SIDE; ++y) {
        live_rows[y] = live_cells[y];
        known_rows[y] = known_cells[y];
        for (x = 0; x < SIDE; ++x) {
            live_cells[y][x].feat = FLOOR;
            known_cells[y][x].feat = FLOOR;
        }
    }
    live.height = live.width = known.height = known.width = SIDE;
    live.squares = live_rows;
    known.squares = known_rows;
    flag_on(terrain[GOLD_MAGMA].flags, TF_SIZE, TF_GOLD);
    flag_on(terrain[GOLD_QUARTZ].flags, TF_SIZE, TF_GOLD);
    f_info = terrain;
    live_cells[3][2].feat = VEIN;
    known_cells[2][2].feat = GOLD_MAGMA;
    known_cells[5][5].feat = GOLD_QUARTZ;
    if (treasures) {
        live_cells[0][1].feat = GOLD_MAGMA;
        live_cells[1][1].feat = GOLD_MAGMA;
        live_cells[1][3].feat = GOLD_QUARTZ;
        live_cells[4][4].feat = GOLD_MAGMA;
        live_cells[3][5].feat = GOLD_QUARTZ;
        live_cells[5][3].feat = GOLD_QUARTZ;
        live_cells[5][5].feat = GOLD_MAGMA;
        live_cells[6][5].feat = GOLD_QUARTZ;
    }
    owner.cave = &known;
    owner.upkeep = &upkeep;
    owner.grid = center;
    upkeep.redraw = 0x42;
    player = &owner;
    cave = &live;
    Rand_quick = true;
    Rand_value = 386719;
    change_count = 0;
    messages_init();
    result = effect_handler_DETECT_ORE(&invocation);
    rng = Rand_value;
    next = randint0(100000);
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%" PRIu32 "\t%d\t",
        scenario, origin.what, aware, ident, center.x, center.y, width, height,
        treasures, result, invocation.ident, upkeep.redraw, rng, next);
    for (y = 0; y < SIDE; ++y) {
        for (x = 0; x < SIDE; ++x) printf("%d", known_cells[y][x].feat);
    }
    printf("\t");
    for (i = 0; i < change_count; ++i) {
        printf("%s%d,%d", i ? ";" : "", changes[i].x, changes[i].y);
    }
    printf("\t%u\t%s\t!\n", messages_num(), messages_num() ? message_str(0) : "");
    messages_free();
    cave = NULL;
    player = NULL;
    f_info = NULL;
}

int main(void)
{
    puts("case\torigin\taware\tident_in\tpx\tpy\tx\ty\ttreasures\treturned\tident\tredraw\trng\tnext\tmemory\tmap\tmessage_count\tmessage\tend");
    event_add_handler(EVENT_MAP, observe_map, NULL);
    run_case("center", source_player(), true, false, loc(3, 3), 2, 2, true);
    run_case("stale", source_player(), true, false, loc(3, 3), 2, 2, false);
    run_case("unaware", source_player(), false, true, loc(3, 3), 2, 2, false);
    run_case("unaware-found", source_player(), false, false, loc(3, 3), 2, 2, true);
    run_case("silent-found", source_none(), true, false, loc(3, 3), 2, 2, true);
    run_case("silent-empty", source_none(), true, false, loc(3, 3), 2, 2, false);
    run_case("top-edge", source_monster(1), true, false, loc(1, 1), 4, 3, true);
    run_case("bottom-edge", source_player(), true, false, loc(5, 5), 3, 4, true);
    run_case("zero-width", source_player(), true, false, loc(3, 3), 0, 3, true);
    run_case("negative-height", source_player(), true, false, loc(3, 3), 3, -1, true);
    return 0;
}
