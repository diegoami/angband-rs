/* Synthetic T6.10 capture built against the pinned C test core. */
#include "angband.h"
#include "init.h"
#include "game-world.h"
#include "cmd-core.h"
#include "obj-gear.h"
#include "player.h"
#include "player-birth.h"
#include "player-timed.h"
#include "z-rand.h"

static unsigned reset_calls = 0;

/* Substitute a controlled store reset without store stock. Consume
   three distinct draws here to detect loss or reordering of the seam. */
void __wrap_store_reset(void) {
    ++reset_calls;
    (void) randint0(13);
    (void) randint0(127);
    (void) randint1(23);
}

static void record_report(uint32_t seed, int mode) {
    printf("birth\t%u\t%u\t%u\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u",
        seed, player->race->ridx, player->class->cidx, mode,
        player->age, player->ht, player->wt, player->hitdie, player->expfact,
        player->lev, player->mhp, player->chp, player->msp, player->csp,
        player->au, player->au_birth, player->timed[TMD_FOOD],
        player->upkeep->total_weight, player->upkeep->equip_cnt,
        seed_flavor, seed_randart);
    printf("\t%d\t%d\t%d\t%d\t%d\t%d", player->state.speed, player->state.num_blows,
        player->state.cur_light, player->state.ac, player->state.to_h, player->state.to_d);
    for (int i = 0; i < STAT_MAX; i++) printf("\t%d", player->stat_birth[i]);
    for (int i = 0; i < PY_MAX_LEVEL; i++) printf("\t%d", player->player_hp[i]);
    for (size_t i = 0; i < OF_SIZE; i++) printf("\t%u", player->obj_k->flags[i]);
    for (int i = 0; i < ELEM_MAX; i++) printf("\t%d", player->obj_k->el_info[i].res_level);
    printf("\t%d\t%u\t%u", player->class->magic.total_spells, state_i, Rand_value);
    for (struct object *obj = player->gear; obj; obj = obj->next) {
        int slot = -1;
        for (int i = 0; i < player->body.count; ++i) {
            if (player->body.slots[i].obj == obj) { slot = i; break; }
        }
        printf("\t%d,%d,%u,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d", obj->tval,
            obj->sval, obj->number, slot, obj->timeout, obj->pval, obj->weight, obj->to_h,
            obj->to_d, obj->to_a, obj->known->number, obj->known->pval,
            obj->known->notice, obj->kind->aware);
    }
    printf("\t%d\t%d\n", randint0(100000), (int) player->hist.next);
}

static void record_controls(const char *id) {
    printf("controls\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%s",
        id, player->age, player->ht, player->wt, player->chp, player->csp,
        player->au_birth, state_i, player->full_name);
    for (int i = 0; i < STAT_MAX; i++) printf("\t%d", player->stat_birth[i]);
    putchar('\n');
}

static void capture_controls(void) {
    struct command choose = {0};
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    Rand_value = 0;
    state_i = 0;
    Rand_state_init(777);
    Rand_quick = false;
    do_cmd_birth_init(NULL);
    do_cmd_birth_reset(NULL);
    cmd_set_arg_choice(&choose, "choice", 1);
    do_cmd_choose_class(&choose);
    record_controls("points");
    do_cmd_roll_stats(NULL);
    record_controls("rolled");
    do_cmd_prev_stats(NULL);
    record_controls("previous");

    my_strcpy(player->full_name, "Tester IV", sizeof(player->full_name));
    do_cmd_birth_init(NULL);
    do_cmd_birth_reset(NULL);
    record_controls("quickstart");
    cmd_set_arg_choice(&choose, "choice", STAT_STR);
    do_cmd_buy_stat(&choose);
    record_controls("buy");
    do_cmd_sell_stat(&choose);
    record_controls("sell");
}

int main(int argc, char **argv) {
    if (argc != 2) return 6;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    const uint32_t seeds[] = {1, 17, 101, 2026, 65535};
    for (size_t s = 0; s < N_ELEMENTS(seeds); ++s) {
        for (size_t r = 0; r <= 10; ++r) {
            for (size_t c = 0; c <= 8; ++c) {
                struct player_race const *r_info = player_id2race(r);
                struct player_class const *c_info = player_id2class(c);
                if (!r_info || !c_info) return 1;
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
                Rand_state_init(seeds[s]);
                Rand_quick = false;
                if (!player_make_simple(r_info->name, c_info->name, NULL)) return 2;
                if (reset_calls != 1) return 3;
                record_report(seeds[s], 0);
            }
        }
    }

    /* Exercise the in-memory birth randarts branch and no-kit options.
       The fixture discards the generated file after collecting numeric state. */
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = true;
    player->opts.opt[OPT_birth_start_kit] = false;
    player->opts.opt[OPT_birth_know_runes] = true;
    player->opts.opt[OPT_birth_know_flavors] = true;
    reset_calls = 0;
    seed_randart = 0;
    Rand_value = 0;
    state_i = 0;
    Rand_state_init(17);
    Rand_quick = false;
    if (!player_make_simple("Kobold", "Mage", "Randart")) return 4;
    if (reset_calls != 1) return 5;
    record_report(17, 1);
    /* A numeric artifact row sampled solely to show birth installed the replacement set. */
    printf("artifact\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n",
       a_info[20].tval, a_info[20].sval, a_info[20].to_h, a_info[20].to_d,
       a_info[20].to_a, a_info[20].alloc_prob, a_info[20].level);
    capture_controls();
    cleanup_angband();
    return 0;
}
