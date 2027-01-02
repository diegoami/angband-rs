#include "angband.h"
#include "init.h"
#include "player.h"
#include "cmd-core.h"
#include "player-spell.h"

static bool even(const struct player *p, int index)
{
    return index % 2 == 0;
}

static bool learnable(const struct player *p, int index)
{
    return spell_okay_to_study(p, index);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("query\tclass\tfirst\tsecond\tresult");
    for (int cidx = 0; cidx < 9; ++cidx) {
        struct player p = {0};
        p.class = player_id2class(cidx);
        if (!p.class) return 2;
        int total = p.class->magic.total_spells;
        player_spells_init(&p);
        for (int index = -1; index <= total; ++index) {
            for (int level = 1; level <= 50; level += 49) {
                p.lev = level;
                if (index >= 0 && index < total) p.spell_flags[index] = index % 3 == 0 ? PY_SPELL_LEARNED : 0;
                const struct class_spell *spell = spell_by_index(&p, index);
                printf("spell\t%d\t%d\t%d\t", cidx, index, level);
                if (spell) printf("%d,%d,%d,%d,%d,%d,%s,", spell->sidx, spell->bidx, spell->slevel,
                    spell->smana, spell->sfail, spell->sexp, spell->name);
                else fputs("-,", stdout);
                printf("%d\n", spell_okay_to_study(&p, index));
            }
        }
        p.lev = 20;
        for (const struct player_class *owner = classes; owner; owner = owner->next) {
            for (int b = 0; b < owner->magic.num_books; ++b) {
                const struct class_book *requested = &owner->magic.books[b];
                struct object object = { .tval = requested->tval, .sval = requested->sval };
                const struct class_book *book = player_object_to_book(&p, &object);
                printf("book\t%d\t%d\t%d\t%d,%d,%d\n", cidx, requested->tval, requested->sval,
                    book ? (int)(book - p.class->magic.books) : -1,
                    spell_book_count_spells(&p, &object, even), spell_book_count_spells(&p, &object, learnable));
            }
        }
        player_spells_free(&p);
    }
    cleanup_angband();
    return 0;
}
