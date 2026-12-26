/* Compare the pinned partial stack merge on synthetic records. */
#include <stdio.h>
#include "angband.h"
#include "init.h"
#include "obj-pile.h"

static struct object_base base = { .max_stack = 10 };
static struct object_kind kinds[TV_MAX];
static struct flavor wand_flavor;
static struct effect dest_effect;
static struct effect source_effect;

static struct object stack(uint8_t tval, uint8_t number, int16_t pval, int16_t timeout)
{
    return (struct object) {
        .kind = &kinds[tval],
        .tval = tval,
        .number = number,
        .pval = pval,
        .timeout = timeout,
        .time = { .base = 5 },
    };
}

static void print_record(const char *label, int position, const struct object *object)
{
    int effect = object->effect == &dest_effect ? 1 : object->effect == &source_effect ? 2 : 0;
    printf("partial-stack %s %d %u %d %d %zu %u %u %d %d\n", label, position,
        object->number, object->pval, object->timeout, object->note, object->origin,
        object->origin_depth, effect, object->to_d);
}

static void run_numeric_cases(void)
{
    const struct {
        const char *label;
        int tval;
        uint8_t count1;
        int16_t pval1;
        int16_t timeout1;
        uint8_t count2;
        int16_t pval2;
        int16_t timeout2;
        object_stack_t mode1, mode2;
    } cases[] = {
        { "pack-wand", TV_WAND, 4, 9, 0, 9, 25, 0, OSTACK_PACK, OSTACK_PACK },
        { "first-quiver-rod", TV_ROD, 2, 0, 8, 8, 0, 23, OSTACK_QUIVER, OSTACK_PACK },
        { "rod-room", TV_ROD, 5, 0, 29, 7, 0, 19, OSTACK_QUIVER, OSTACK_PACK },
        { "second-quiver-wand", TV_WAND, 8, 16, 0, 4, 9, 0, OSTACK_PACK, OSTACK_QUIVER },
        { "narrowing-wand", TV_WAND, 8, 7, 0, 4, 32760, 0, OSTACK_PACK, OSTACK_QUIVER },
        { "second-quiver-rod", TV_ROD, 8, 0, 21, 4, 0, 8, OSTACK_PACK, OSTACK_QUIVER },
        { "rod-full-destination", TV_ROD, 8, 0, 35, 4, 0, 8, OSTACK_PACK, OSTACK_QUIVER },
        { "both-quiver-ammo", TV_ARROW, 5, 0, 0, 10, 0, 0, OSTACK_QUIVER, OSTACK_QUIVER },
        { "money-cap", TV_GOLD, 4, 30000, 0, 9, 5000, 0, OSTACK_PACK, OSTACK_PACK },
    };
    size_t i;
    for (i = 0; i < N_ELEMENTS(cases); ++i) {
        struct object dest = stack(cases[i].tval, cases[i].count1, cases[i].pval1, cases[i].timeout1);
        struct object source = stack(cases[i].tval, cases[i].count2, cases[i].pval2, cases[i].timeout2);
        dest.origin = ORIGIN_FLOOR;
        dest.origin_depth = 4;
        source.note = 17;
        source.origin = ORIGIN_DROP;
        source.origin_depth = 7;

        object_absorb_partial(&dest, &source, cases[i].mode1, cases[i].mode2);
        print_record(cases[i].label, 0, &dest);
        print_record(cases[i].label, 1, &source);
    }
}

static void run_knowledge_case(void)
{
    struct object dest = stack(TV_WAND, 4, 12, 0);
    struct object source = stack(TV_WAND, 9, 25, 0);
    struct object known_dest = stack(TV_WAND, 4, 4, 0);
    struct object known_source = stack(TV_WAND, 8, 17, 0);
    struct object learned = { .to_d = 1 };
    struct player observer = { .obj_k = &learned, .gear = &dest, .gear_k = &known_dest };

    dest.known = &known_dest;
    dest.next = &source;
    dest.effect = &dest_effect;
    dest.to_d = 7;
    source.known = &known_source;
    source.prev = &dest;
    source.effect = &source_effect;
    source.note = 17;
    source.to_d = 7;
    known_dest.next = &known_source;
    known_dest.notice = OBJ_NOTICE_ASSESSED;
    known_source.prev = &known_dest;
    known_source.effect = &source_effect;
    known_source.note = 25;
    known_source.notice = OBJ_NOTICE_ASSESSED;
    player = &observer;

    object_absorb_partial(&known_dest, &known_source, OSTACK_PACK, OSTACK_PACK);
    print_record("gear-known", 0, &known_dest);
    print_record("gear-known", 1, &known_source);
    object_absorb_partial(&dest, &source, OSTACK_PACK, OSTACK_PACK);
    print_record("gear-after", 0, &dest);
    print_record("gear-after", 1, &source);
    print_record("gear-after", 2, &known_dest);
    print_record("gear-after", 3, &known_source);
    player = NULL;
}

int main(void)
{
    size_t tval;
    struct angband_constants constants = {
        .quiver_slot_size = 12, .thrown_quiver_mult = 2, .ordinary_kind_max = TV_MAX,
    };
    z_info = &constants;
    for (tval = 0; tval < TV_MAX; ++tval) {
        kinds[tval].kidx = tval;
        kinds[tval].tval = tval;
        kinds[tval].base = &base;
    }
    kinds[TV_WAND].flavor = &wand_flavor;
    run_numeric_cases();
    run_knowledge_case();
    return 0;
}
