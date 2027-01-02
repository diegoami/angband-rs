#include "angband.h"
#include "init.h"
#include "player.h"
#include "cmd-core.h"
#include "player-spell.h"
#include "z-virt.h"

static void print_bytes(const uint8_t *bytes, int count)
{
    if (count == 0) {
        putchar('-');
        return;
    }
    for (int i = 0; i < count; ++i) printf("%02x", bytes[i]);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("class\tpreloaded\tflags\torder");
    for (int cidx = 0; cidx < 9; ++cidx) {
        for (int preloaded = 0; preloaded < 2; ++preloaded) {
            struct player p = {0};
            uint8_t *initial_flags = NULL;
            uint8_t *initial_order = NULL;
            p.class = player_id2class(cidx);
            if (!p.class) return 2;
            if (preloaded) {
                initial_flags = p.spell_flags = mem_alloc(3);
                initial_order = p.spell_order = mem_alloc(3);
                memcpy(initial_flags, (uint8_t[]){1, 2, 4}, 3);
                memcpy(initial_order, (uint8_t[]){7, 8, 9}, 3);
            }
            player_spells_init(&p);
            int count = p.class->magic.total_spells;
            if (count == 0) count = preloaded ? 3 : 0;
            printf("%d\t%d\t", cidx, preloaded);
            print_bytes(p.spell_flags, count);
            putchar('\t');
            print_bytes(p.spell_order, count);
            putchar('\n');
            if (initial_flags != p.spell_flags) mem_free(initial_flags);
            if (initial_order != p.spell_order) mem_free(initial_order);
            player_spells_free(&p);
        }
    }
    cleanup_angband();
    return 0;
}
