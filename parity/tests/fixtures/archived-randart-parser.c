#include "angband.h"
#include "datafile.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-init.h"
#include "z-file.h"

int main(int argc, char **argv)
{
    const struct object_kind *item, *gold, *pile, *curse_kind, *curse_template;
    int i;
    if (argc != 3) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    if (strcmp(argv[2], "missing")) {
        char path[1024];
        FILE *active;
        int byte;
        if (!dir_create(ANGBAND_DIR_USER)) return 3;
        path_build(path, sizeof(path), ANGBAND_DIR_USER, "randart.txt");
        active = fopen(path, "wb");
        if (!active) return 4;
        while ((byte = getchar()) != EOF) {
            if (fputc(byte, active) == EOF) return 5;
        }
        if (ferror(stdin) || fclose(active)) return 6;
    }
    item = unknown_item_kind;
    gold = unknown_gold_kind;
    pile = pile_kind;
    curse_kind = curse_object_kind;
    curse_template = curses[1].obj->kind;

    cleanup_parser(&artifact_parser);
    if (run_parser(&randart_parser)) return 2;
    printf("%s\t%u\t%d\t%d\n", argv[2], (unsigned)z_info->a_max,
        item == unknown_item_kind && gold == unknown_gold_kind && pile == pile_kind
            && curse_kind == curse_object_kind,
        curse_template == curses[1].obj->kind);
    for (i = 0; i < z_info->a_max; ++i) {
        const struct artifact *a = &a_info[i];
        printf("A\t%u\t%u\t%u\t%d,%d,%d\t%d\t%s\t%s\n", (unsigned)a->aidx,
            a->next ? (unsigned)a->next->aidx : 0, (unsigned)aup_info[i].aidx,
            aup_info[i].created, aup_info[i].seen, aup_info[i].everseen,
            a->level, a->name ? a->name : "-", a->text ? a->text : "-");
    }
    cleanup_angband();
    return 0;
}
