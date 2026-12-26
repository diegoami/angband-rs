/* Exercise the pinned static numeric effect query with synthetic records. */
#include "obj-info.c"
#include "store.h"

enum effect_ref { NO_EFFECT = -1, AIMED, PLAIN, CHAIN };
enum activation_ref { NO_ACTIVATION = -1, ACTIVATION, NULL_ACTIVATION };
enum location { CARRIED, STOCK_NORMAL, STOCK_HOME };

static struct effect usual[] = {
    [AIMED] = { .index = EF_BOLT },
    [PLAIN] = { .index = EF_HEAL_HP },
    [CHAIN] = { .index = EF_HEAL_HP, .next = &usual[AIMED] },
};
static struct effect activation_effect = { .index = EF_HEAL_HP };
static struct activation sample_activations[] = {
    [ACTIVATION] = { .level = 40, .effect = &activation_effect },
    [NULL_ACTIVATION] = { .level = 14 },
};
static struct artifact artifact = { .level = 55 };
static struct object_kind kinds[TV_MAX];
static struct store stock[2] = { { .feat = FEAT_STORE_MAGIC }, { .feat = FEAT_HOME } };

struct sample {
    const char *label;
    int tval;
    enum effect_ref effect, known;
    enum activation_ref activation;
    bool artifact;
    enum location location;
    random_value time;
};

#define STANDARD_TIME { .base = 5, .dice = 2, .sides = 4, .m_bonus = 3 }

static const struct sample cases[] = {
    { "known-aimed-wand", TV_WAND, AIMED, AIMED, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "known-plain-wand", TV_WAND, PLAIN, PLAIN, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "unknown-wand", TV_WAND, PLAIN, NO_EFFECT, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "unknown-rod", TV_ROD, PLAIN, NO_EFFECT, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "unknown-staff", TV_STAFF, AIMED, NO_EFFECT, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "unknown-potion", TV_POTION, AIMED, NO_EFFECT, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "store-potion", TV_POTION, AIMED, NO_EFFECT, NO_ACTIVATION, false, STOCK_NORMAL, STANDARD_TIME },
    { "home-potion", TV_POTION, AIMED, NO_EFFECT, NO_ACTIVATION, false, STOCK_HOME, STANDARD_TIME },
    { "store-wand", TV_WAND, PLAIN, NO_EFFECT, NO_ACTIVATION, false, STOCK_NORMAL, STANDARD_TIME },
    { "store-ring", TV_RING, AIMED, NO_EFFECT, ACTIVATION, false, STOCK_NORMAL, STANDARD_TIME },
    { "known-activation", TV_RING, AIMED, AIMED, ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "artifact-difficulty", TV_RING, AIMED, AIMED, ACTIVATION, true, CARRIED, STANDARD_TIME },
    { "unknown-null", TV_WAND, NO_EFFECT, AIMED, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "known-null", TV_WAND, NO_EFFECT, NO_EFFECT, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "null-activation", TV_RING, AIMED, AIMED, NULL_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "negative-minimum", TV_WAND, AIMED, AIMED, NO_ACTIVATION, false, CARRIED, { -3, 2, 4, 1 } },
    { "signed-bonus", TV_WAND, AIMED, AIMED, NO_ACTIVATION, false, CARRIED, { 3, 2, 4, 65535 } },
    { "no-positive-recharge", TV_WAND, AIMED, AIMED, NO_ACTIVATION, false, CARRIED, { 2, 1, 1, 32768 } },
    { "known-scroll", TV_SCROLL, AIMED, AIMED, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "known-food", TV_FOOD, AIMED, AIMED, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
    { "known-chain", TV_WAND, CHAIN, CHAIN, NO_ACTIVATION, false, CARRIED, STANDARD_TIME },
};

static struct effect *lookup(enum effect_ref id)
{
    return id == NO_EFFECT ? NULL : &usual[id];
}

static void check(const struct sample *sample)
{
    struct object known = { .effect = lookup(sample->known) };
    struct object obj = {
        .kind = &kinds[sample->tval], .tval = sample->tval, .known = &known,
        .effect = lookup(sample->effect), .time = sample->time,
        .activation = sample->activation == NO_ACTIVATION ? NULL : &sample_activations[sample->activation],
        .artifact = sample->artifact ? &artifact : NULL,
    };
    struct effect *effect = &usual[AIMED];
    bool aimed = true, available;
    int min_recharge = -10, max_recharge = -10, failure = -10;
    int owner;
    stock[0].stock = sample->location == STOCK_NORMAL ? &obj : NULL;
    stock[1].stock = sample->location == STOCK_HOME ? &obj : NULL;
    available = obj_known_effect(&obj, &effect, &aimed, &min_recharge, &max_recharge, &failure);
    owner = effect ? (effect == &activation_effect ? 2 : 1) : 0;
    printf("known-item-effect %s [%d, %d, %d, %d, %d, %d, %d]\n", sample->label,
           available, owner, effect ? effect->index : 0, aimed, min_recharge, max_recharge, failure);
    stock[0].stock = NULL;
    stock[1].stock = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .store_max = 2 };
    static struct player actor = { .state.skills = { [SKILL_DEVICE] = 30 } };
    size_t i;
    z_info = &constants;
    player = &actor;
    stores = stock;
    Rand_quick = true;
    Rand_value = 321;
    for (i = 0; i < TV_MAX; ++i) {
        kinds[i] = (struct object_kind){ .kidx = i, .tval = i, .level = 22 };
    }
    for (i = 0; i < sizeof(cases) / sizeof(*cases); ++i) check(&cases[i]);
    return Rand_value == 321 ? 0 : 1;
}
