#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"

static struct connector *slots[8];

static void observed_free(void *allocation)
{
    if (allocation) {
        for (size_t i = 0; i < N_ELEMENTS(slots); ++i) {
            if (slots[i] == allocation) slots[i] = NULL;
        }
    }
    mem_free(allocation);
}

/* PINNED_GENERATION_CLEANUP */

static void run(int scenario)
{
    struct dun_data workspace = {0};
    struct angband_constants constants = { .level_room_max = 3 };
    z_info = &constants;
    dun = &workspace;
    for (size_t i = 0; i < N_ELEMENTS(slots); ++i) {
        slots[i] = mem_zalloc(sizeof(*slots[i]));
        slots[i]->grid = loc(i, i + 1);
    }
    workspace.ent = mem_zalloc(3 * sizeof(*workspace.ent));
    if (scenario >= 1) {
        workspace.join = slots[0];
        slots[0]->next = slots[3];
        workspace.cent = mem_zalloc(sizeof(*workspace.cent));
        workspace.ent_n = mem_zalloc(3 * sizeof(*workspace.ent_n));
        workspace.ent[0] = mem_zalloc(sizeof(**workspace.ent));
    }
    if (scenario == 2) {
        workspace.one_off_above = slots[2];
        workspace.one_off_below = slots[5];
        slots[5]->next = slots[6];
        workspace.ent2room = mem_zalloc(3 * sizeof(*workspace.ent2room));
        workspace.ent2room[0] = mem_zalloc(2 * sizeof(**workspace.ent2room));
        workspace.ent2room[1] = mem_zalloc(2 * sizeof(**workspace.ent2room));
        workspace.door = mem_zalloc(sizeof(*workspace.door));
        workspace.wall = mem_zalloc(sizeof(*workspace.wall));
        workspace.tunn = mem_zalloc(sizeof(*workspace.tunn));
    }
    cleanup_dun_data(&workspace);
    printf("%d", scenario);
    for (size_t i = 0; i < N_ELEMENTS(slots); ++i) {
        printf("\t%d", slots[i] ? slots[i]->grid.y : -1);
        mem_free(slots[i]);
    }
    puts("");
    dun = NULL;
    z_info = NULL;
}

int main(void)
{
    for (int scenario = 0; scenario < 3; ++scenario) run(scenario);
    return 0;
}
