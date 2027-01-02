#include "angband.h"
#include "mon-util.h"

int main(void)
{
    puts("flag\tdescription");
    for (int flag = RF_NONE; flag <= RF_MAX; ++flag) {
        const char *description = describe_race_flag(flag);
        printf("%d\t%s\n", flag, description[0] ? description : "-");
    }
    return 0;
}
