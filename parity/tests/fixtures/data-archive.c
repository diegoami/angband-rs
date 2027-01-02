#include "angband.h"
#include "datafile.h"
#include "init.h"
#include "z-file.h"

static bool write_file(const char *directory, const char *name, const char *content)
{
    char path[1024];
    path_build(path, sizeof(path), directory, name);
    FILE *file = fopen(path, "wb");
    if (!file) return false;
    bool written = fputs(content, file) >= 0;
    return fclose(file) == 0 && written;
}

static void read_file(const char *directory, const char *name)
{
    char path[1024];
    path_build(path, sizeof(path), directory, name);
    FILE *file = fopen(path, "rb");
    if (!file) {
        fputs("-", stdout);
        return;
    }
    int byte;
    while ((byte = fgetc(file)) != EOF) putchar(byte);
    fclose(file);
}

static bool archive(const char *case_name, const char *suffix, const char *target,
    const char *source)
{
    if (source && !write_file(ANGBAND_DIR_USER, "record.txt", source)) return false;
    file_archive("record", suffix);
    printf("%s\t", case_name);
    read_file(ANGBAND_DIR_USER, "record.txt");
    putchar('\t');
    read_file(ANGBAND_DIR_ARCHIVE, target);
    putchar('\n');
    return true;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER) || !dir_create(ANGBAND_DIR_ARCHIVE)) return 2;
    puts("operation\tsource\ttarget");
    if (!archive("default", NULL, "record_1.txt", "first")) return 3;
    if (!archive("next", NULL, "record_2.txt", "second")) return 4;
    set_archive_user_prefix("person-");
    if (!archive("prefixed", NULL, "person-record_1.txt", "prefixed")) return 5;
    if (!archive("suffix", "done", "person-record_done.txt", "custom")) return 6;
    if (!archive("replace", "done", "person-record_done.txt", "replacement")) return 7;
    set_archive_user_prefix(NULL);
    char path[1024];
    path_build(path, sizeof(path), ANGBAND_DIR_ARCHIVE, "record_3.txt");
    if (!dir_create(path)) return 8;
    if (!archive("skip-directory", NULL, "record_4.txt", "fourth")) return 9;
    if (!archive("empty-suffix", "", "record_.txt", "empty")) return 10;
    if (!archive("missing-source", "missing", "record_missing.txt", NULL)) return 11;
    set_archive_user_prefix(NULL);
    return 0;
}
