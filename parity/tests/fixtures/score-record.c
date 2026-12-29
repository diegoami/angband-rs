#include "angband.h"
#include "buildid.h"
#include "game-world.h"
#include "player.h"
#include "score.h"

static void hex(const void *start, size_t length)
{
    const unsigned char *data = start;
    while (length--) printf("%02x", (unsigned)*data++);
}

static void capture(int index, int exp, int gold, int turns, int max_depth, int depth,
        int level, int max_level, unsigned race_id, unsigned class_id, int uid,
        int year, int month, int day, const char *name, const char *reason)
{
    struct player_race race = { .ridx = race_id };
    struct player_class class = { .cidx = class_id };
    struct player p = {
        .max_exp = exp, .au = gold, .lev = level, .max_lev = max_level,
        .depth = depth, .max_depth = max_depth, .race = &race, .class = &class,
    };
    my_strcpy(p.full_name, name, sizeof(p.full_name));
    turn = turns;
    player_uid = uid;
    struct tm calendar = { .tm_year = year - 1900, .tm_mon = month - 1, .tm_mday = day };
    time_t death = year ? mktime(&calendar) : 0;
    struct high_score output;
    memset(&output, 'Z', sizeof(output));
    build_score(&output, &p, reason, year ? &death : NULL);

    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%d\t%d\t%d\t%d\t",
        index, exp, gold, turns, max_depth, depth, level, max_level, race_id, class_id,
        uid, year, month, day);
    hex(name, strlen(name));
    putchar('\t');
    hex(reason, strlen(reason));
    putchar('\t');
    hex(buildid, strlen(buildid));
    putchar('\t');
    hex(&output, sizeof(output));
    putchar('\n');
}

int main(void)
{
    puts("case\texp\tgold\tturn\tmax_depth\tdepth\tlevel\tmax_level\trace\tclass\tuid"
        "\tyear\tmonth\tday\tname\treason\tbuild\trecord");
    capture(0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, "Tester", "");
    capture(1, 123, 546, 789, 26, 22, 16, 23, 5, 6, 789, 2024, 2, 29,
        "Score check", "synthetic");
    capture(2, 2000000000, 1670000000, 2000000001, 99, 99, 50, 50, 105, 165, 123456789,
        1970, 1, 1, "0123456789ABCDEFGHIJKLMN", "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    capture(3, -313, -22, -15, 0, -1, 0, 2, 24, 12, 31, 999, 12, 31,
        "0123456789abcd\xc2\xb5", "end");
    capture(4, 600, 5, 9, 14, 3, 5, 11, 1, 2, 123, 10000, 1, 1,
        "", "calendar bound");
    return 0;
}
