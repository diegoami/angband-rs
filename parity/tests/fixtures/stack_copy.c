/* Compare stack operations with the pinned C core on synthetic records. */
#include <stdio.h>
#include <string.h>

#include "angband.h"
#include "init.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "object.h"

static void ordinary_copy(void)
{
    struct object_kind kind = { 0 };
    struct ego_item ego = { 0 };
    struct artifact artifact = { 0 };
    struct object previous = { 0 }, next = { 0 }, known = { .number = 5 };
    bool brands[] = { false, true, false };
    bool slays[] = { false, false, true };
    struct curse_data curses[] = { { 0, 0 }, { 9, 12 }, { 0, 0 } };
    char message[] = "synthetic effect";
    struct object source = {
        .kind = &kind, .ego = &ego, .artifact = &artifact,
        .prev = &previous, .next = &next, .known = &known,
        .oidx = 2, .grid = { .x = 7, .y = 8 }, .number = 5,
        .tval = TV_POTION, .pval = 11, .timeout = 17, .note = 73,
        .brands = brands, .slays = slays, .curses = curses,
        .effect_msg = message
    };
    struct object copy = { 0 };

    previous.next = &source;
    next.prev = &source;
    object_copy(&copy, &source);
    printf("stack-copy ordinary %d %d %d %u %d %d %u %zu %d\n",
           copy.kind == source.kind && copy.ego == source.ego &&
               copy.artifact == source.artifact,
           !copy.prev && !copy.next, copy.known == source.known,
           copy.oidx, copy.grid.x, copy.grid.y, copy.number, copy.note,
           strcmp(copy.effect_msg, source.effect_msg) == 0);
    copy.brands[1] = false;
    copy.slays[2] = false;
    copy.curses[1].power = 2;
    printf("stack-copy owned-properties %d %d %d\n",
           source.brands[1], source.slays[2], source.curses[1].power);
    object_wipe(&copy);

    object_copy_amt(&copy, &source, 2);
    printf("stack-copy ordinary-quantity %u %d %d %zu\n",
           copy.number, copy.pval, copy.timeout, copy.note);
    object_wipe(&copy);
}

static void quantity_copies(void)
{
    struct object source = { .number = 5, .tval = TV_WAND, .pval = 13 };
    struct object copy = { 0 };
    struct object *split;

    object_copy_amt(&copy, &source, 2);
    printf("stack-copy wand-quantity %u %d %u %d\n",
           copy.number, copy.pval, source.number, source.pval);

    split = object_split(&source, 0);
    printf("stack-copy empty-split %u %d %u %d\n",
           split->number, split->pval, source.number, source.pval);
    object_free(split);

    source = (struct object) {
        .number = 5, .tval = TV_ROD, .pval = 29,
        .time = { .base = 4, .dice = 1, .sides = 5, .m_bonus = 10 },
        .timeout = 32
    };
    object_copy_amt(&copy, &source, 2);
    printf("stack-copy rod-capped %u %d %d %d\n",
           copy.number, copy.timeout, copy.pval, source.timeout);
    source.timeout = 9;
    object_copy_amt(&copy, &source, 2);
    printf("stack-copy rod-remaining %u %d %d %d\n",
           copy.number, copy.timeout, copy.pval, source.timeout);

    source.timeout = 32;
    split = object_split(&source, 2);
    printf("stack-copy rod-split %u %d %d %u %d\n",
           split->number, split->timeout, split->pval, source.number, source.timeout);
    object_free(split);
}

static void linked_split(void)
{
    bool known_brands[] = { false, true, false };
    struct object next = { 0 }, known_next = { 0 };
    struct object known = {
        .number = 7, .tval = TV_WAND, .pval = 8, .note = 9,
        .oidx = 4, .next = &known_next, .brands = known_brands
    };
    struct object source = {
        .number = 5, .tval = TV_WAND, .pval = 13, .note = 7,
        .oidx = 4, .next = &next, .known = &known
    };
    struct object *split, *split_known;

    next.prev = &source;
    known_next.prev = &known;
    split = object_split(&source, 2);
    split_known = split->known;

    printf("stack-copy wand-split %u %d %u %d %u %d %u %d\n",
           split->number, split->pval, source.number, source.pval,
           split_known->number, split_known->pval, known.number, known.pval);
    split_known->brands[1] = false;
    printf("stack-copy split-identity %d %d %u %u %u %u %zu %zu %d\n",
           source.next == &next && known.next == &known_next && source.known == &known,
           !split->prev && !split->next && !split_known->prev && !split_known->next &&
               split_known != &known && !split_known->known,
           source.oidx, known.oidx, split->oidx, split_known->oidx,
           split->note, split_known->note, known.brands[1]);
    object_free(split_known);
    object_free(split);
}

int main(void)
{
    static struct angband_constants constants = {
        .brand_max = 3, .slay_max = 3, .curse_max = 3
    };
    z_info = &constants;
    ordinary_copy();
    quantity_copies();
    linked_split();
    return 0;
}
