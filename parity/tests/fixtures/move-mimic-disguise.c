/* The capture script supplies the common floor fixture and the pinned helper. */
#include "mon-util.h"

/* PINNED_MIMIC_MOVE */

enum move_flags {
    MOVE_FLOOR = 1, MOVE_MEMORY = 2, MOVE_CARRY = 4, MOVE_FORGET = 8, MOVE_PEER = 16,
};

static void inspect_mimic_slot(const char *scenario, unsigned id)
{
    const struct object *real = cave->objects[id];
    const struct object *known = actor.cave->objects[id];
    printf("mimic-move %s slot %u %u %d %d %d %d %u %d %d %d %u\n",
        scenario, id, real != NULL, real ? real->mimicking_m_idx : 0,
        real ? real->held_m_idx : 0, real ? real->grid.x : 0, real ? real->grid.y : 0,
        known != NULL, known ? known->held_m_idx : 0, known ? known->grid.x : 0,
        known ? known->grid.y : 0, known && (known->notice & OBJ_NOTICE_IMAGINED));
}

static void move_case(const char *scenario, unsigned flags)
{
    setup();
    open_square(start);
    if (flags & MOVE_FLOOR) open_square(right);
    if (flags & MOVE_MEMORY) {
        sqinfo_on(square(cave, start)->info, SQUARE_VIEW);
        sqinfo_on(square(cave, start)->info, SQUARE_SEEN);
    }
    struct monster_race race = { 0 };
    if (flags & MOVE_CARRY) rf_on(race.flags, RF_MIMIC_INV);
    struct monster *mon = cave_monster(cave, 7);
    *mon = (struct monster){ .midx = 7, .grid = start, .race = &race };
    struct object *disguise = item(WAND, 1, false);
    if (flags & MOVE_FORGET) {
        object_free(disguise->known);
        disguise->known = NULL;
    }
    disguise->mimicking_m_idx = mon->midx;
    bool note = true;
    CHECK(floor_carry(cave, start, disguise, &note) && note);
    mon->mimicked_obj = disguise;
    upkeep.object = disguise;
    sqinfo_off(square(cave, start)->info, SQUARE_VIEW);
    sqinfo_off(square(cave, start)->info, SQUARE_SEEN);
    if (flags & MOVE_PEER) {
        CHECK(floor_carry(cave, right, item(WAND, 1, false), &note) && note);
    }

    move_mimicked_object(cave, mon, start, right);
    const struct object *moved_head = square_object(cave, right);
    const struct object *known_source = square_object(actor.cave, start);
    printf("mimic-move %s summary %d %d %d %d %d %d %" PRIu32 " %u\n",
        scenario, mon->mimicked_obj ? mon->mimicked_obj->oidx : 0,
        mon->held_obj ? mon->held_obj->oidx : 0, !square_object(cave, start),
        moved_head ? moved_head->oidx : 0, known_source ? known_source->oidx : 0,
        upkeep.object ? upkeep.object->oidx : 0, Rand_value, (unsigned)messages_num());
    for (unsigned id = 1; id <= 3; ++id) inspect_mimic_slot(scenario, id);
    teardown();
}

int main(void)
{
    z_info = &bounds;
    k_info = kinds;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_OBJECT);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    move_case("floor", MOVE_FLOOR | MOVE_PEER);
    move_case("remembered", MOVE_FLOOR | MOVE_MEMORY);
    move_case("inventory", MOVE_CARRY);
    move_case("discard", 0);
    move_case("unobserved", MOVE_FLOOR | MOVE_FORGET);
    return EXIT_SUCCESS;
}
