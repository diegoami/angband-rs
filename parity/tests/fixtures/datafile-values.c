#include "angband.h"
#include "datafile.h"
#include "obj-properties.h"

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    ang_file *file = file_open(argv[1], MODE_WRITE, FTYPE_TEXT);
    if (!file) return 1;

    bitflag flags[1] = { 0 };
    char twenty[21], thirty_seven[38], three_hundred[301], long_flag[1101];
    memset(twenty, 'a', 20); twenty[20] = 0;
    memset(thirty_seven, 'b', 37); thirty_seven[37] = 0;
    memset(three_hundred, 'c', 300); three_hundred[300] = 0;
    memset(long_flag, 'd', 1100); long_flag[1100] = 0;
    const char *names[] = { NULL, twenty, thirty_seven, "end", three_hundred,
        "", "beyond", NULL, "ignored" };

    file_put(file, "# flags\n");
    write_flags(file, "flags:", flags, 1, names);
    for (int i = 1; i <= 8; ++i) flag_on(flags, 1, i);
    write_flags(file, "flags:", flags, 1, names);
    names[2] = three_hundred;
    write_flags(file, "prefix:", flags, 1, names);
    names[1] = long_flag;
    file_put(file, "# long flag\n");
    write_flags(file, "long:", flags, 1, names);
    file_put(file, "\n# modifiers\n");
    int mods[OBJ_MOD_MAX] = { 0 };
    write_mods(file, mods);
    mods[0] = -1;
    mods[OBJ_MOD_MAX - 1] = 17;
    write_mods(file, mods);
    for (size_t i = 0; i < OBJ_MOD_MAX; ++i)
        mods[i] = i % 2 ? INT_MAX : INT_MIN;
    write_mods(file, mods);
    file_put(file, "# resistances\n");
    struct element_info elements[ELEM_MAX] = { 0 };
    write_elements(file, elements);
    elements[1].res_level = -1;
    elements[ELEM_MAX - 1].res_level = 3;
    write_elements(file, elements);
    for (size_t i = 0; i < ELEM_MAX; ++i)
        elements[i].res_level = (int)(i % 7) - 3;
    write_elements(file, elements);
    return file_close(file) ? 0 : 1;
}
