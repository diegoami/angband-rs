#include "angband.h"
#include "init.h"
#include "score.h"

static struct high_score score(char name, const char *points, bool winner)
{
    struct high_score record = { 0 };
    if (!name) return record;
    strcpy(record.what, "4.2");
    strcpy(record.pts, points);
    strcpy(record.gold, "12");
    strcpy(record.turns, "345");
    strcpy(record.day, "20261229");
    record.who[0] = name;
    strcpy(record.uid, "67");
    strcpy(record.p_r, "1");
    strcpy(record.p_c, "2");
    strcpy(record.cur_lev, "3");
    strcpy(record.cur_dun, "4");
    strcpy(record.max_lev, "5");
    strcpy(record.max_dun, "6");
    strcpy(record.how, winner ? WINNING_HOW : "test");
    return record;
}

static void hex(const void *start, size_t len)
{
    const unsigned char *bytes = start;
    while (len--) printf("%02x", (unsigned)*bytes++);
}

static void read_case(const char *file, int index, size_t capacity,
        const struct high_score *input, size_t bytes)
{
    struct high_score output[5];
    for (size_t i = 0; i < N_ELEMENTS(output); ++i) output[i] = score('S', "99", false);
    if (input) {
        FILE *stream = fopen(file, "wb");
        if (!stream || fwrite(input, 1, bytes, stream) != bytes || fclose(stream)) abort();
    } else {
        remove(file);
    }
    size_t read = highscore_read(output, capacity);
    printf("read\t%d\t%zu\t%zu\t", index, capacity, read);
    if (!input) putchar('-');
    else hex(input, bytes);
    putchar('\t');
    hex(output, sizeof(output));
    putchar('\n');
}

static void add_case(int index, size_t capacity, const char *points, bool winner)
{
    struct high_score output[] = {
        score('A', "40", true), score('B', "30", false), score('C', "10", false),
        score(0, "", false), score('S', "99", false),
    };
    struct high_score entry = score('X', points, winner);
    size_t slot = highscore_add(&entry, output, capacity);
    printf("add\t%d\t%zu\t%zu\t-\t", index, capacity, slot);
    hex(output, sizeof(output));
    putchar('\n');
}

int main(int argc, char **argv)
{
    if (argc != 2 || sizeof(struct high_score) != 126) return 1;
    ANGBAND_DIR_SCORES = argv[1];
    char file[1024];
    if (snprintf(file, sizeof(file), "%s/scores.raw", argv[1]) >= (int)sizeof(file)) return 1;
    puts("operation\tcase\tcapacity\tresult\tinput\toutput");
    struct high_score input[] = {
        score('L', "12", false), score('W', "8", true), score('H', "30", false),
    };
    read_case(file, 0, 4, NULL, 0);
    read_case(file, 1, 4, input, 0);
    read_case(file, 2, 4, input, sizeof(input));
    read_case(file, 3, 4, input, sizeof(input[0]) + 24);
    read_case(file, 4, 4, input, sizeof(input[0]) + sizeof(input[1]) - sizeof(input[1].how));
    read_case(file, 5, 2, input, sizeof(input));
    read_case(file, 6, 0, input, sizeof(input));
    memset(input[1].pts, '!', sizeof(input[1].pts));
    read_case(file, 7, 4, input, sizeof(input));
    add_case(0, 3, "30", false);
    add_case(1, 3, "3", true);
    add_case(2, 3, "1", false);
    add_case(3, 1, "2", false);
    add_case(4, 4, "2", false);
    return remove(file) != 0;
}
