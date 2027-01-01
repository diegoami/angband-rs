#include "angband.h"
#include "z-color.h"

/* PINNED_RENDERER_COLORS */

int main(void)
{
    const char codes[] = { 'd', 'w', 'G', 0, ' ', '#', (char)0x80, (char)0xff };
    const int counts[] = { 0, 3, 8, 8 };
    for (size_t scenario = 0; scenario < N_ELEMENTS(counts); ++scenario) {
        if (scenario == 3) color_table[12].index_char = '#';
        int attributes[] = { 91, 92, 93, 94, 95, 96, 97, 98 };
        convert_chars_to_attrs(codes, counts[scenario], attributes);
        printf("%zu", scenario);
        for (size_t i = 0; i < N_ELEMENTS(attributes); ++i) printf("\t%d", attributes[i]);
        puts("");
    }
    return 0;
}
