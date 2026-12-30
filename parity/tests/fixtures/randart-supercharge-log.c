#include "angband.h"
#include "init.h"
#include "obj-power.h"
#include "obj-randart.h"
#include "object.h"
#include "z-file.h"
#include "z-rand.h"
#include <inttypes.h>

static ang_file *log_file;
/* PINNED_FUNCTION */

struct example {
    const char *name;
    int tval;
    uint32_t seed;
    int target;
    int weights[ART_IDX_TOTAL];
};

static const struct example examples[] = {
    { "quiet-no-ability", TV_RING, 1, 200, { 0 } },
    { "dice-before-blows", TV_SWORD, 1, 200,
        { [ART_IDX_MELEE_DICE_SUPER] = 16, [ART_IDX_MELEE_BLOWS_SUPER] = 16 } },
    { "blows-after-failed-dice", TV_HAFTED, 1, 200,
        { [ART_IDX_MELEE_BLOWS_SUPER] = 16 } },
    { "shots-before-might", TV_BOW, 123, 200,
        { [ART_IDX_BOW_SHOTS_SUPER] = 16, [ART_IDX_BOW_MIGHT_SUPER] = 16,
          [ART_IDX_GEN_AC_SUPER] = 16 } },
    { "might-after-failed-shots", TV_BOW, 123, 200,
        { [ART_IDX_BOW_MIGHT_SUPER] = 16 } },
    { "general-speed-before-boot-speed", TV_BOOTS, 7, 200,
        { [ART_IDX_GEN_SPEED_SUPER] = 16, [ART_IDX_BOOT_SPEED] = 16 } },
    { "boot-speed-after-failed-general", TV_BOOTS, 7, 200,
        { [ART_IDX_BOOT_SPEED] = 16 } },
    { "ordinary-armor-and-speed", TV_HARD_ARMOR, 991, 200,
        { [ART_IDX_GEN_AC_SUPER] = 16, [ART_IDX_GEN_SPEED_SUPER] = 16 } },
    { "melee-armor-and-aggravation", TV_POLEARM, 26, 301,
        { [ART_IDX_MELEE_AC_SUPER] = 16, [ART_IDX_WEAPON_AGGR] = 16 } },
    { "nonweapon-aggravation", TV_GLOVES, 19, 301,
        { [ART_IDX_NONWEAPON_AGGR] = 16 } },
    { "aggravation-target-boundary", TV_GLOVES, 19, 300,
        { [ART_IDX_NONWEAPON_AGGR] = 16 } },
};

int main(int argc, char **argv)
{
    struct angband_constants constants = { .a_max = 16 };
    if (argc != 2) return 2;
    z_info = &constants;
    puts("case\ttval\tseed\ttarget\tdice\tarmor\tblows\tshots\tmight\tspeed\taggravate\tquick\tnext");
    for (size_t i = 0; i < N_ELEMENTS(examples); ++i) {
        const struct example *example = &examples[i];
        int weights[ART_IDX_TOTAL];
        struct artifact artifact = { .tval = example->tval, .dd = 1, .to_a = 3 };
        struct artifact_set_data data = { .art_probs = weights };
        memcpy(weights, example->weights, sizeof(weights));
        Rand_quick = true;
        Rand_value = example->seed;
        log_file = file_open(argv[1], MODE_WRITE, FTYPE_TEXT);
        if (!log_file) return 3;
        try_supercharge(&artifact, example->target, &data);
        if (!file_close(log_file)) return 4;
        uint32_t checkpoint = Rand_value;
        int following = randint0(65536);
        printf("%s\t%d\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%d\n",
            example->name, example->tval, example->seed, example->target, artifact.dd,
            artifact.to_a, artifact.modifiers[OBJ_MOD_BLOWS], artifact.modifiers[OBJ_MOD_SHOTS],
            artifact.modifiers[OBJ_MOD_MIGHT], artifact.modifiers[OBJ_MOD_SPEED],
            of_has(artifact.flags, OF_AGGRAVATE), checkpoint, following);
        FILE *input = fopen(argv[1], "rb");
        if (!input) return 5;
        char line[256];
        while (fgets(line, sizeof(line), input)) printf("log\t%s", line);
        if (ferror(input) || fclose(input)) return 6;
    }
    return 0;
}
