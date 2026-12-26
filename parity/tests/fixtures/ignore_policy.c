/* Compare ignore settings and category matching with the pinned C functions. */
#include "init.h"
#include "obj-ignore.h"
#include "player.h"

extern struct init_module ignore_module;

static void report(const char *test, int value)
{
    printf("ignore-policy %s %d\n", test, value);
}

static bool clear_levels(void)
{
    for (size_t i = 0; i < ignore_size; ++i) {
        if (ignore_level[i] != IGNORE_NONE) return false;
    }
    return true;
}

static bool clear_egos(void)
{
    for (int i = 0; i < z_info->e_max; ++i) {
        for (size_t j = 0; j < ignore_size; ++j) {
            if (ego_ignore_types[i][j]) return false;
        }
    }
    return true;
}

static void report_name(const char *test, ignore_type_t category)
{
    printf("ignore-policy %s %s\n", test, ignore_name_for_type(category));
}

int main(void)
{
    static struct object_kind kinds[] = {
        { .tval = TV_SOFT_ARMOR, .name = "Test \xff" "Robe" },
        { .tval = TV_SOFT_ARMOR, .name = "Test robe" },
        { .tval = TV_BOW, .name = "Test Crossbow Bow" },
        { .tval = TV_DRAG_ARMOR, .name = "Test Power Red" },
        { .tval = TV_SWORD, .name = "Test Sword" },
        { .tval = TV_FLASK, .name = "Test Flask" },
    };
    static const char *const cases[] = {
        "robe", "lowercase-robe", "bow-order", "dragon-order", "ordinary-sword", "uncategorized"
    };
    static struct angband_constants limits = { .k_max = N_ELEMENTS(kinds), .e_max = 2 };
    struct poss_item robe = { .kidx = 0 };
    struct poss_item other = { .kidx = 5, .next = &robe };
    struct ego_item ego = { .poss_items = &other };
    struct player_upkeep upkeep = { 0 };
    struct player actor = { .upkeep = &upkeep };
    z_info = &limits;
    k_info = kinds;

    for (int i = 0; i < limits.k_max; ++i) {
        struct object obj = { .tval = kinds[i].tval, .kind = &kinds[i] };
        report(cases[i], ignore_type_of(&obj));
    }
    report("ego-robe", ego_has_ignore_type(&ego, ITYPE_ROBE));
    report("ego-body-armor", ego_has_ignore_type(&ego, ITYPE_BODY_ARMOR));
    report("ego-unrelated-category", ego_has_ignore_type(&ego, ITYPE_BOW));
    report_name("robe-name", ITYPE_ROBE);
    report_name("none-name", ITYPE_NONE);
    report_name("sentinel-name", ITYPE_MAX);

    ignore_module.init();
    report("startup-quality-clear", clear_levels());
    report("startup-egos-clear", clear_egos());
    player = &actor;
    upkeep.notice = 1;
    ego_ignore_toggle(1, ITYPE_ROBE);
    report("ego-toggle-on", ego_is_ignored(1, ITYPE_ROBE));
    upkeep.notice = 1;
    ego_ignore_toggle(1, ITYPE_ROBE);
    report("ego-toggle-off", ego_is_ignored(1, ITYPE_ROBE));
    report("ego-toggle-notice", upkeep.notice);
    player = NULL;
    for (int i = 0; i < limits.k_max; ++i) kinds[i].ignore = 0xff;
    for (size_t j = 0; j < ignore_size; ++j) {
        ignore_level[j] = IGNORE_ALL;
        for (int i = 0; i < limits.e_max; ++i) ego_ignore_types[i][j] = true;
    }
    kinds[0].aware = true;
    kinds[0].note_aware = 19;
    ignore_birth_init();
    bool clear_kinds = true;
    for (int i = 0; i < limits.k_max; ++i) {
        if (kinds[i].ignore) clear_kinds = false;
    }
    report("birth-quality-reset", clear_levels());
    report("birth-egos-reset", clear_egos());
    report("birth-kinds-reset", clear_kinds);
    report("birth-keeps-awareness-and-note", kinds[0].aware && kinds[0].note_aware == 19);
    ignore_module.cleanup();
    return 0;
}
