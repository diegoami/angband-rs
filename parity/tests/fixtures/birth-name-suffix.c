#include "angband.h"
#include "player-birth.h"

int main(void)
{
    const char *names[] = { "", "Alric", "Alric ", "Alric  ", "Alric the",
        "Ael\t", "Sméagol", "雪", " " };
    const char *suffixes[] = { "", "I", "II", "IV", "VIII", "XIII", "XL",
        "XCIX", "MMMDCCCLXXXVIII", "IIVX", "VIi", "x", "Z", "IV ",
        "V\t", "IIIIα", "CV, ", "I\nV" };
    puts("name_bytes\toffset");
    for (size_t i = 0; i < N_ELEMENTS(names); ++i) {
        for (size_t j = 0; j < N_ELEMENTS(suffixes); ++j) {
            char name[96];
            snprintf(name, sizeof(name), "%s%s", names[i], suffixes[j]);
            const char *start = find_roman_suffix_start(name);
            if (!name[0]) putchar('-');
            for (const unsigned char *p = (const unsigned char *)name; *p; ++p)
                printf("%02x", (unsigned)*p);
            printf("\t%td\n", start ? start - name : -1);
        }
    }
    return 0;
}
