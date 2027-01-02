/* Capture the pinned C birth store reset without consuming additional draws. */
#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "player.h"
#include "player-birth.h"
#include "store.h"
#include "z-rand.h"

static uint32_t current_seed;
static unsigned reset_calls;

static void capture_rng(const char *phase)
{
    size_t i;
    printf("rng\t%u\t%s\t%u\t%u\t%u\t%u\t%u", current_seed, phase,
        state_i, Rand_value, (unsigned)Rand_quick, seed_flavor, seed_randart);
    for (i = 0; i < RAND_DEG; ++i) printf("\t%u", STATE[i]);
    putchar('\n');
}

static void capture_object(const struct object *obj)
{
    size_t i;
    printf("\t%d\t%d\t%d\t%u\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%u",
        obj->kind ? (int)obj->kind->kidx : -1, obj->tval, obj->sval,
        obj->number, obj->to_h, obj->to_d, obj->to_a, obj->pval, obj->timeout,
        obj->ego ? (int)obj->ego->eidx : -1, obj->weight, obj->ac, obj->dd,
        obj->ds, obj->notice, obj->origin);
    for (i = 0; i < OBJ_MOD_MAX; ++i) printf("\t%d", obj->modifiers[i]);
    for (i = 0; i < OF_SIZE; ++i) printf("\t%u", obj->flags[i]);
    for (i = 0; i < ELEM_MAX; ++i)
        printf("\t%d\t%u", obj->el_info[i].res_level, obj->el_info[i].flags);
}

static void capture_stock(void)
{
    int i;
    for (i = 0; i < z_info->store_max; ++i) {
        const struct store *store = &stores[i];
        const struct object *real = store->stock;
        const struct object *known = store->stock_k;
        unsigned slot = 0;
        assert(store->owner);
        printf("store\t%u\t%d\t%d\t%u\t%u\n", current_seed,
            i, store->feat, store->owner->oidx, store->stock_num);
        for (; real && known; real = real->next, known = known->next, ++slot) {
            assert(real->known == known);
            assert(!real->artifact);
            assert(!real->oidx && !known->oidx);
            printf("item\t%u\t%d\t%u\t%u", current_seed, i, slot, real->kind->aware);
            capture_object(real);
            capture_object(known);
            putchar('\n');
        }
        assert(!real && !known && slot == store->stock_num);
    }
}

void __real_store_reset(void);

void __wrap_store_reset(void)
{
    ++reset_calls;
    capture_rng("before");
    __real_store_reset();
    capture_rng("after");
    capture_stock();
}

int main(int argc, char **argv)
{
    const uint32_t seeds[] = {1, 17, 101, 2026, 65535};
    size_t i;
    if (argc != 2) return 2;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    for (i = 0; i < N_ELEMENTS(seeds); ++i) {
        current_seed = seeds[i];
        player_init(player);
        character_generated = false;
        options_init_defaults(&player->opts);
        player->opts.opt[OPT_birth_randarts] = false;
        player->opts.opt[OPT_birth_start_kit] = true;
        player->opts.opt[OPT_birth_know_runes] = false;
        player->opts.opt[OPT_birth_know_flavors] = false;
        reset_calls = 0;
        seed_randart = 0;
        Rand_value = 0;
        state_i = 0;
        Rand_state_init(current_seed);
        Rand_quick = false;
        if (!player_make_simple("Human", "Warrior", "Stock probe")) return 3;
        if (reset_calls != 1) return 4;
        capture_rng("birth");
    }
    cleanup_angband();
    return 0;
}
