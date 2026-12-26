/* Compare paired gear insertion and pack counts using synthetic objects. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "init.h"
#include "obj-gear.h"
#include "obj-tval.h"

enum { PACK_SIZE = 23, QUIVER_SIZE = 3 };

struct gear_pair {
    struct object real;
    struct object known;
};

static struct angband_constants constants;
static struct object_base base = { .max_stack = 255 };
static struct object_kind kinds[TV_MAX];

static struct object object(int tval, int number, int note)
{
    struct object result = { .kind = &kinds[tval], .tval = tval, .number = number, .note = note };
    if (tval == TV_HAFTED) of_on(result.flags, OF_THROWING);
    return result;
}

static void append(struct player *p, struct gear_pair *pair, int tval, int number, int note)
{
    pair->real = object(tval, number, note);
    pair->known = pair->real;
    pair->known.pval = 30 + number;
    pair->real.known = &pair->known;
    gear_insert_end(p, &pair->real);
}

static void check_pairs(const char *label, const struct player *p, const int *expected, size_t count)
{
    const struct object *real = p->gear, *known = p->gear_k;
    const struct object *prev = NULL, *prev_known = NULL;
    size_t i;
    printf("gear-insertion %s", label);
    for (i = 0; i < count; ++i) {
        if (!real || !known || real->number != expected[i] || known->number != expected[i] ||
            real->known != known || real->prev != prev || known->prev != prev_known ||
            real->oidx || known->oidx || known->pval != 30 + expected[i]) abort();
        printf(" %d:%d", real->number, known->pval);
        prev = real;
        prev_known = known;
        real = real->next;
        known = known->next;
    }
    printf("\n");
    if (real || known || p->upkeep->total_weight != 201 || p->upkeep->inven_cnt != 4 ||
        p->upkeep->quiver_cnt != 8 || p->upkeep->update != 2 || p->upkeep->notice != 4 ||
        p->upkeep->redraw != 16) abort();
}

static void insertion(void)
{
    struct player_upkeep upkeep = { .total_weight = 201, .inven_cnt = 4, .quiver_cnt = 8, .update = 2, .notice = 4, .redraw = 16 };
    struct player packer = { .upkeep = &upkeep };
    struct gear_pair pairs[3];
    const int first[] = { 4 }, vacancies[] = { 6, 8 }, growth[] = { 6, 8, 10 };

    append(&packer, &pairs[0], TV_POTION, 4, 0);
    check_pairs("head", &packer, first, 1);

    packer.gear = NULL;
    packer.gear_k = NULL;
    append(&packer, &pairs[0], TV_POTION, 6, 0);
    append(&packer, &pairs[1], TV_POTION, 8, 0);
    check_pairs("append-vacancies", &packer, vacancies, 2);
    append(&packer, &pairs[2], TV_POTION, 10, 0);
    check_pairs("append-growth", &packer, growth, 3);
}

static void report_total(const char *label, struct player *p, const struct object *template, bool ignore)
{
    struct object sentinel = { 0 };
    struct object *first = &sentinel;
    uint16_t total = object_pack_total(p, template, ignore, &first);
    if (first == &sentinel) abort();
    printf("pack-total %s %u %d %d\n", label, (unsigned)total,
           first ? first->number : 0, first ? gear_to_label(p, first) : 0);
}

static void counts(void)
{
    struct object *inventory[PACK_SIZE] = { NULL }, *quiver[QUIVER_SIZE] = { NULL };
    struct player_upkeep upkeep = { .inven = inventory, .quiver = quiver };
    struct equip_slot slot = { 0 };
    struct player packer = { .upkeep = &upkeep, .body = { .slots = &slot, .count = 1 } };
    struct gear_pair pairs[8];
    struct object template = object(TV_HAFTED, 1, 1);
    struct object blank_note = object(TV_HAFTED, 1, 0), other_note = object(TV_HAFTED, 1, 2);
    struct object missing = object(TV_ROD, 1, 1);
    struct artifact artifact = { 0 };
    const int numbers[] = { 2, 3, 5, 7, 11, 13, 17, 19 };
    size_t i;

    player = &packer;
    constants.pack_size = PACK_SIZE;
    constants.quiver_size = QUIVER_SIZE;
    for (i = 0; i < sizeof(numbers) / sizeof(*numbers); ++i) {
        append(&packer, &pairs[i], i == 6 ? TV_SCROLL : TV_HAFTED,
               numbers[i], i == 7 ? 0 : (i == 3 ? 2 : 1));
    }
    slot.obj = &pairs[5].real;

    report_total("uncomputed", &packer, &template, true);
    inventory[0] = &pairs[2].real;
    inventory[2] = &pairs[1].real;
    report_total("pack-labels", &packer, &template, true);
    quiver[0] = &pairs[4].real;
    quiver[2] = &pairs[3].real;
    report_total("quiver-labels", &packer, &template, true);
    report_total("matching-inscription", &packer, &template, false);
    report_total("blank-inscription", &packer, &blank_note, false);
    report_total("other-inscription", &packer, &other_note, false);
    report_total("carried-template", &packer, &pairs[3].real, false);
    report_total("equipped-template", &packer, &pairs[5].real, true);
    report_total("no-match", &packer, &missing, true);
    printf("pack-total no-output %u 0 0\n", (unsigned)object_pack_total(&packer, &template, true, NULL));

    inventory[22] = &pairs[0].real;
    report_total("first-uppercase-retained", &packer, &template, true);
    memset(inventory, 0, sizeof(inventory));
    memset(quiver, 0, sizeof(quiver));
    inventory[22] = &pairs[1].real;
    report_total("later-uppercase-ignored", &packer, &template, true);

    pairs[0].real.artifact = &artifact;
    report_total("nonstackable-self", &packer, &pairs[0].real, true);
    player = NULL;
}

static void wrap_total(void)
{
    struct player_upkeep upkeep = { 0 };
    struct player packer = { .upkeep = &upkeep };
    struct gear_pair pairs[258];
    struct object template = object(TV_POTION, 1, 0);
    size_t i;

    player = &packer;
    constants.pack_size = 0;
    constants.quiver_size = 0;
    for (i = 0; i < sizeof(pairs) / sizeof(*pairs); ++i) append(&packer, &pairs[i], TV_POTION, 255, 0);
    report_total("wrapped", &packer, &template, false);
    player = NULL;
}

int main(void)
{
    size_t i;
    z_info = &constants;
    for (i = 0; i < TV_MAX; ++i) kinds[i] = (struct object_kind) { .tval = i, .base = &base };
    insertion();
    counts();
    wrap_total();
    return 0;
}
