/* Exercise only the artifact file lifecycle with synthetic file payloads. */
#include "angband.h"
#include "datafile.h"
#include "game-world.h"
#include "init.h"
#include "z-file.h"

struct file_case {
    const char *name, *archive_name, *archive, *active;
    const char *operation;
};

static void file_path(char path[1024], const char *directory, const char *name)
{
    path_build(path, 1024, directory, name);
}

static void set_contents(const char *path, const char *contents)
{
    remove(path);
    if (!contents) return;
    FILE *file = fopen(path, "wb");
    if (!file || fputs(contents, file) == EOF || fclose(file) != 0) abort();
}

static void dump_contents(const char *path)
{
    FILE *file = fopen(path, "rb");
    if (!file) {
        fputs("-", stdout);
        return;
    }
    int byte;
    while ((byte = fgetc(file)) != EOF) putchar(byte);
    fclose(file);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER) || !dir_create(ANGBAND_DIR_ARCHIVE)) return 2;
    const struct file_case cases[] = {
        { "activate-zero", "randart_00000000.txt", "seed-zero", NULL, "activate" },
        { "activate-replace", "person-randart_0000000a.txt", "seed-ten", "stale", "activate" },
        { "activate-missing", "person-randart_000000ab.txt", NULL, "keep-active", "activate" },
        { "deactivate-high", "person-randart_ffffffff.txt", NULL, "seed-max", "deactivate" },
        { "deactivate-replace", "randart_0000000a.txt", "stale", "current", "deactivate" },
        { "deactivate-missing", "randart_000000a0.txt", "keep-archive", NULL, "deactivate" },
        { "activate-other-seed", "randart_0000000b.txt", NULL, NULL, "activate" },
        { "round-trip", "randart_00000000.txt", "seed-zero", NULL, "round-trip" },
    };
    const char *prefix[] = { NULL, "person-", "person-", "person-", "", NULL, NULL, NULL };
    uint32_t seeds[] = { 0, 0xau, 0xabu, UINT32_MAX, 0xau, 0xa0u, 0xbu, 0 };
    char active[1024];
    file_path(active, ANGBAND_DIR_USER, "randart.txt");
    puts("case\tseed\tprefix\toperation\tarchive_name\tinput_archive\tinput_active\tbefore\tafter\tarchive\tactive");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        const struct file_case *test = &cases[i];
        char archive[1024];
        file_path(archive, ANGBAND_DIR_ARCHIVE, test->archive_name);
        set_contents(archive, test->archive);
        set_contents(active, test->active);
        seed_randart = seeds[i];
        set_archive_user_prefix(prefix[i]);
        bool before = randart_file_exists();
        if (!strcmp(test->operation, "deactivate")) {
            deactivate_randart_file();
        } else {
            activate_randart_file();
            if (!strcmp(test->operation, "round-trip")) {
                if (randart_file_exists() || !file_exists(active)) abort();
                deactivate_randart_file();
            }
        }
        printf("%s\t%lu\t%s\t%s\t%s\t%s\t%s\t%d\t%d\t", test->name,
            (unsigned long)seeds[i], prefix[i] ? prefix[i] : "-",
            test->operation, test->archive_name,
            test->archive ? test->archive : "-", test->active ? test->active : "-",
            before, randart_file_exists());
        dump_contents(archive);
        putchar('\t');
        dump_contents(active);
        putchar('\n');
    }
    set_archive_user_prefix(NULL);
    return 0;
}
