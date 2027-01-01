#include "angband.h"
#include "effect-handler.h"

#include <inttypes.h>

enum operation { CALCULATE, SET, CLEAR };

static void run(const char *scenario, enum operation operation, int base, int dice,
    int sides, int boost, bool use_boost, uint32_t seed)
{
    effect_handler_context_t context = {
        .value = { .base = base, .dice = dice, .sides = sides }, .boost = boost,
    };
    effect_handler_context_t zero = { 0 };
    Rand_quick = true;
    Rand_value = seed;
    int result;
    switch (operation) {
        case SET: result = effect_handler_SET_VALUE(&context); break;
        case CLEAR: result = effect_handler_CLEAR_VALUE(&context); break;
        default: result = effect_calculate_value(&context, use_boost); break;
    }
    int held = effect_calculate_value(&zero, false);
    uint32_t checkpoint = Rand_value;
    int next = randint0(100000);
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%d\t%d\t%" PRIu32 "\t%d\n",
        scenario, operation, base, dice, sides, boost, use_boost, seed, result, held, checkpoint, next);
}

int main(void)
{
    puts("case\top\tbase\tdice\tsides\tboost\tuse_boost\tseed\tresult\thold\trng\tnext");
    run("zero", CALCULATE, 0, 0, 0, 77, true, 17);
    run("negative-base", CALCULATE, -9, 0, 0, 23, true, 17);
    run("negative-dice", CALCULATE, -9, -1, 3, 23, true, 17);
    run("zero-sides", CALCULATE, 0, 2, 0, 23, true, 17);
    run("base-unboosted", CALCULATE, 13, 0, 0, 70, false, 17);
    run("base-boosted", CALCULATE, 13, 0, 0, 70, true, 17);
    run("ordinary-dice", CALCULATE, 2, 3, 4, 33, false, 17);
    run("boosted-dice", CALCULATE, 2, 3, 4, 33, true, 17);
    run("negative-boost-rounding", CALCULATE, -20, 1, 3, 33, true, 17);
    run("fixed-dice", CALCULATE, 7, 3, 1, 19, true, 17);
    run("fixed-set", SET, 8, 2, 5, 90, true, 17);
    run("fixed-read", CALCULATE, 9, 10, 10, 120, true, 101);
    run("fixed-set-again", SET, 9, 10, 10, 120, true, 101);
    run("fixed-read-again", CALCULATE, 7, 4, 4, 0, false, 65535);
    run("fixed-clear", CLEAR, 8, 2, 5, 90, true, 17);
    run("roll-after-clear", CALCULATE, 9, 10, 10, 120, true, 101);
    run("zero-set", SET, -8, 0, 0, 90, true, 17);
    run("roll-after-zero", CALCULATE, 9, 1, 4, 17, true, 17);
    run("negative-set", SET, -9, 1, 3, 90, true, 17);
    run("negative-fixed-read", CALCULATE, 9, 10, 10, 90, true, 101);
    run("negative-clear", CLEAR, 0, 0, 0, 0, false, 17);
    run("final-roll", CALCULATE, 3, 1, 8, 12, true, 1);
    return 0;
}
