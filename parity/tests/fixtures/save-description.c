#include "angband.h"
#include "savefile.h"

int main(int argc, char **argv)
{
    for (int i = 1; i < argc; ++i) {
        const char *description = savefile_get_description(argv[i]);
        if (!description) {
            puts("missing");
            continue;
        }
        printf("hex:");
        for (const unsigned char *p = (const unsigned char *)description; *p; ++p) {
            printf("%02x", *p);
        }
        putchar('\n');
    }
    return 0;
}
