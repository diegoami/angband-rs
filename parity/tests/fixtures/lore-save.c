#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "mon-spell.h"
#include "monster.h"
#include "obj-tval.h"
#include "object.h"
#include "z-file.h"

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 7;

    struct angband_constants constants = { .r_max = 4, .mon_blows_max = 2 };
    struct monster_base base = { .name = "Field" };
    struct monster_race catalog[4] = {
        { 0 },
        { .name = "Lumen", .base = &base },
        { .name = "Unseen" },
        { .name = "Quartz", .base = &base },
    };
    struct blow_method method = { .name = "Tap" };
    struct blow_effect effect = { .name = "Ripple" };
    struct monster_blow observed[2] = {
        { .method = &method, .effect = &effect, .dice = { 2, 1, 3, 5 }, .times_seen = 9 },
        { .method = &method, .effect = &effect, .dice = { 4, 2, 6, 0 }, .times_seen = 1 },
    };
    bool known[] = { true, false };
    struct object_kind dummy = { .name = "& Dummy~", .tval = TV_POTION };
    struct object_kind token = { .name = "& Token~", .tval = TV_RING };
    struct monster_drop base_drop = { .tval = TV_RING, .percent_chance = 20, .min = 1, .max = 2 };
    struct monster_drop drop = { .next = &base_drop, .kind = &dummy, .percent_chance = 100, .min = 2, .max = 5 };
    struct monster_friends servant = {
        .race = &catalog[2], .role = MON_GROUP_SERVANT, .percent_chance = 30, .number_dice = 2, .number_side = 3,
    };
    struct monster_friends friend = {
        .next = &servant, .race = &catalog[3], .role = MON_GROUP_MEMBER, .percent_chance = 70, .number_dice = 1, .number_side = 5,
    };
    struct monster_friends_base friend_base = {
        .base = &base, .role = MON_GROUP_BODYGUARD, .percent_chance = 85, .number_dice = 1, .number_side = 2,
    };
    struct monster_mimic tail = { .kind = &token };
    struct monster_mimic mimic = { .next = &tail, .kind = &dummy };
    struct monster_lore lore[4] = {
        { .sights = 1 },
        {
            .sights = 3, .deaths = 4, .tkills = 5, .wake = 6, .ignore = 7, .cast_innate = 8, .cast_spell = 9,
            .blows = observed, .blow_known = known, .drops = &drop, .friends = &friend,
            .friends_base = &friend_base, .mimic_kinds = &mimic,
        },
        { 0 },
        { .all_known = true, .blows = observed, .blow_known = known },
    };
    z_info = &constants;
    r_info = catalog;
    l_list = lore;
    rf_on(lore[1].flags, RF_OPEN_DOOR);
    rsf_on(lore[1].spell_flags, RSF_HEAL);
    rsf_on(lore[1].spell_flags, RSF_BLINK);
    rsf_on(catalog[1].spell_flags, RSF_HEAL);

    const char *name = "lore-synthetic.txt";
    char path[1024];
    path_build(path, sizeof(path), ANGBAND_DIR_USER, name);
    FILE *target = fopen(path, "wb");
    if (!target) return 2;
    fputs("stale", target);
    if (fclose(target) || !lore_save(name)) return 3;
    if (rsf_has(lore[1].spell_flags, RSF_BLINK)) return 4;
    target = fopen(path, "rb");
    if (!target) return 5;
    char buffer[1024];
    size_t bytes;
    while ((bytes = fread(buffer, 1, sizeof(buffer), target)) > 0) {
        if (fwrite(buffer, 1, bytes, stdout) != bytes) return 6;
    }
    return ferror(target) || fclose(target);
}
