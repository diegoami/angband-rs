#include "angband.h"
#include "obj-desc.h"

#define BUFFER_SIZE 32

static void record(const char *label, const char output[BUFFER_SIZE])
{
    printf("name-case %s ", label);
    for (size_t i = 0; i < BUFFER_SIZE; ++i) {
        printf("%02x", (unsigned int)(unsigned char)output[i]);
    }
    putchar('\n');
}

int main(void)
{
    static struct object_base bases[] = {
        { .name = NULL },
        { .name = "& Crate~" },
        { .name = "" },
        { .name = "& Inde|x|xes|" },
    };
    const struct {
        const char *label;
        size_t max;
        int tval;
        bool plural;
    } base_cases[] = {
        { "base-singular", BUFFER_SIZE, 1, false },
        { "base-plural", BUFFER_SIZE, 1, true },
        { "base-irregular", BUFFER_SIZE, 3, true },
        { "base-suffix-bound", 6, 1, true },
        { "base-absent", BUFFER_SIZE, 0, true },
        { "base-empty", BUFFER_SIZE, 2, false },
    };
    struct flavor flavor = { .text = "& Mist~|s|z|", .fidx = 84 };
    const struct {
        const char *label;
        size_t max;
        struct flavor *flavor;
        bool aware;
        bool easy_know;
    } kind_cases[] = {
        { "kind-unaware", BUFFER_SIZE, &flavor, false, false },
        { "kind-flavor-bound", 6, &flavor, false, false },
        { "kind-aware", BUFFER_SIZE, &flavor, true, false },
        { "kind-easy-know", BUFFER_SIZE, &flavor, false, true },
        { "kind-no-flavor", BUFFER_SIZE, NULL, false, false },
    };
    char output[BUFFER_SIZE];

    kb_info = bases;
    for (size_t i = 0; i < N_ELEMENTS(base_cases); ++i) {
        memset(output, '?', sizeof(output));
        object_base_name(output, base_cases[i].max, base_cases[i].tval,
                         base_cases[i].plural);
        record(base_cases[i].label, output);
    }

    for (size_t i = 0; i < N_ELEMENTS(kind_cases); ++i) {
        struct object_kind kind = {
            .name = "& Inde|x|xes|",
            .flavor = kind_cases[i].flavor,
            .aware = kind_cases[i].aware,
        };
        memset(output, '?', sizeof(output));
        object_kind_name(output, kind_cases[i].max, &kind,
                         kind_cases[i].easy_know);
        record(kind_cases[i].label, output);
    }

    memset(output, '?', sizeof(output));
    memcpy(output, "+ ", 2);
    obj_desc_name_format(output, sizeof(output), 2, "& # Crate~", "wax box~", true);
    record("format-prefix", output);
    return 0;
}
