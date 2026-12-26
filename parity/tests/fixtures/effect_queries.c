/* Standalone numeric evidence driver for the Rust effect query test. */
#include <inttypes.h>

#include "angband.h"
#include "effects.h"
#include "effects-info.h"
#include "object.h"
#include "player-timed.h"
#include "project.h"
#include "z-color.h"

static void link_effects(struct effect *effects, size_t count)
{
    size_t i;
    for (i = 1; i < count; ++i) effects[i - 1].next = &effects[i];
}

static dice_t *fixed_dice(const char *text)
{
    dice_t *dice = dice_new();
    if (!dice_parse_string(dice, text)) abort();
    return dice;
}

static void describe(const char *name, struct effect *effect, bool only_first)
{
    textblock *block;
    const wchar_t *text;
    const uint8_t *attrs;
    uint64_t hash = UINT64_C(0xcbf29ce484222325);
    size_t index;
    Rand_quick = false;
    state_i = 0;
    Rand_state_init(7);
    block = effect_describe(effect, "sample ", 25, only_first);
    text = textblock_text(block);
    attrs = textblock_attrs(block);
    for (index = 0; text[index]; ++index) {
        hash = (hash ^ (uint32_t) text[index]) * UINT64_C(0x100000001b3);
        hash = (hash ^ attrs[index]) * UINT64_C(0x100000001b3);
    }
    printf("%s %zu %016" PRIx64 " %" PRIu32 "\n", name, index, hash, state_i);
    textblock_free(block);
}

static void summaries(void)
{
    struct timed_failure failures[] = {
        { .code = TMD_FAIL_FLAG_RESIST, .idx = 2 },
        { .code = TMD_FAIL_FLAG_VULN, .idx = 2 },
        { .code = TMD_FAIL_FLAG_OBJECT, .idx = OF_SEE_INVIS },
        { .code = TMD_FAIL_FLAG_RESIST, .idx = 4 },
        { .code = TMD_FAIL_FLAG_VULN, .idx = 5 },
        { .code = TMD_FAIL_FLAG_PLAYER, .idx = 1 },
    };
    dice_t *two = fixed_dice("2"), *zero = fixed_dice("0");
    struct effect effects[] = {
        { .index = EF_SELECT },
        { .index = EF_SET_VALUE, .dice = two },
        { .index = EF_TIMED_SET, .subtype = TMD_FAST, .dice = zero },
        { .index = EF_CLEAR_VALUE },
        { .index = EF_TIMED_DEC, .subtype = TMD_FAST, .dice = two },
        { .index = EF_TELEPORT },
        { .index = EF_DAMAGE },
    };
    struct effect_object_property *summary, *property;
    size_t index;
    int count;
    for (index = 1; index < N_ELEMENTS(failures); ++index)
        failures[index - 1].next = &failures[index];
    timed_effects[TMD_FAST].fail = failures;
    timed_effects[TMD_FAST].oflag_dup = OF_FREE_ACT;
    timed_effects[TMD_FAST].oflag_syn = true;
    timed_effects[TMD_FAST].temp_resist = 2;
    timed_effects[TMD_FAST].temp_brand = 3;
    timed_effects[TMD_FAST].temp_slay = 4;
    link_effects(effects, N_ELEMENTS(effects));
    summary = effect_summarize_properties(effects, &count);
    printf("unsummarized %d\n", count);
    for (property = summary; property;) {
        struct effect_object_property *next = property->next;
        printf("property %d %d %d %d\n", property->kind, property->idx,
            property->reslevel_min, property->reslevel_max);
        mem_free(property);
        property = next;
    }
    timed_effects[TMD_FAST].fail = NULL;
    dice_free(two);
    dice_free(zero);
}

int main(void)
{
    struct projection projection_data[] = {
        { .player_desc = "ochre", .desc = "ochre" },
        { .player_desc = "silver", .desc = "silver" },
    };
    struct effect shared[] = {
        { .index = EF_SET_VALUE, .dice = fixed_dice("2d6") },
        { .index = EF_DAMAGE, .dice = fixed_dice("9") },
        { .index = EF_HEAL_HP, .dice = fixed_dice("3") },
        { .index = EF_CLEAR_VALUE },
        { .index = EF_TELEPORT, .dice = fixed_dice("19") },
    };
    struct effect breath[] = {
        { .index = EF_RANDOM, .dice = fixed_dice("2") },
        { .index = EF_BREATH, .subtype = 0, .other = 30, .dice = fixed_dice("1d4") },
        { .index = EF_BREATH, .subtype = 1, .other = 30, .dice = fixed_dice("1d4") },
        { .index = EF_DAMAGE, .dice = fixed_dice("3d4") },
    };
    struct effect mixed[] = {
        { .index = EF_SELECT, .dice = fixed_dice("3") },
        { .index = EF_NONE },
        { .index = EF_BALL, .subtype = 1, .radius = 2, .dice = fixed_dice("2d3") },
        { .index = EF_HEAL_HP, .dice = fixed_dice("5") },
        { .index = EF_DAMAGE, .dice = fixed_dice("3d4") },
    };

    projections = projection_data;
    link_effects(shared, N_ELEMENTS(shared));
    link_effects(breath, N_ELEMENTS(breath));
    link_effects(mixed, N_ELEMENTS(mixed));
    describe("shared first", shared, true);
    describe("shared full", shared, false);
    describe("breath first", breath, true);
    describe("breath full", breath, false);
    describe("mixed first", mixed, true);
    describe("mixed full", mixed, false);
    printf("aim %d %d %d\n", effect_aim(NULL), effect_aim(shared), effect_aim(mixed));
    summaries();
    for (size_t i = 0; i < N_ELEMENTS(shared); ++i) dice_free(shared[i].dice);
    for (size_t i = 0; i < N_ELEMENTS(breath); ++i) dice_free(breath[i].dice);
    for (size_t i = 0; i < N_ELEMENTS(mixed); ++i) dice_free(mixed[i].dice);
    return 0;
}
