#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "object.h"
#include "obj-gear.h"
#include "obj-ignore.h"
#include "obj-knowledge.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "player-birth.h"
#include "player-history.h"
#include "player-util.h"
#include "score.h"
#include "store.h"
#include "z-rand.h"

static const char *note_of(const struct object *obj)
{
    return obj->note ? quark_str(obj->note) : "-";
}

static void item(const struct object *obj)
{
    printf("\t%d:%d:%d", obj->kind->aware, obj->known->effect != NULL,
        obj->known->activation != NULL);
}

static void tail(void)
{
    printf("\t%u\t%d\t%u", player->upkeep->update, randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
}

static void autoinscribe(int mode, struct object *weapon)
{
    int rune = -1;
    for (int i = 0; i < max_runes(); ++i)
        if (streq(rune_name(i), "aggravation")) rune = i;
    if (rune < 0) exit(3);
    struct object *floor = NULL;
    of_on(weapon->flags, OF_AGGRAVATE);
    if (mode != 0) of_on(player->obj_k->flags, OF_AGGRAVATE);
    else of_off(player->obj_k->flags, OF_AGGRAVATE);
    rune_set_note(rune, mode == 4 ? NULL : "@A");
    if (mode == 2) weapon->note = quark_add("keep");
    if (mode == 3) weapon->note = quark_add("x@Ay");
    if (mode == 6) weapon->note = quark_add(
        "012345678901234567890123456789012345678901234567890123456789012345678901234567");
    if (mode == 5) {
        cave = cave_new(5, 5);
        player->grid = loc(2, 2);
        floor = object_new();
        object_copy(floor, weapon);
        floor->prev = floor->next = NULL;
        floor->known = NULL;
        cave->squares[2][2].obj = floor;
    }
    rune_autoinscribe(player, mode == 7 ? 0 : rune);
    printf("%d\t%s", mode, floor ? note_of(floor) : "-");
    for (struct object *obj = player->gear; obj; obj = obj->next)
        printf("\t%s", note_of(obj));
    tail();
    if (floor) {
        cave->squares[2][2].obj = NULL;
        cave = NULL;
    }
}

static void die(int mode)
{
    struct store *home = &stores[f_info[FEAT_HOME].shopnum - 1];
    struct object *source = NULL;
    for (struct object *obj = player->gear; obj; obj = obj->next) {
        obj->kind->aware = false;
        obj->known->effect = NULL;
        obj->known->activation = NULL;
        if (!source && obj->effect) source = obj;
    }
    if (!source) exit(4);
    struct object *stored = object_new();
    object_copy(stored, source);
    stored->prev = stored->next = NULL;
    stored->known = object_new();
    object_set_base_known(player, stored);
    home->stock = stored;
    home->stock_num = 1;
    history_add(player, "Missed a thing", HIST_ARTIFACT_UNKNOWN);

    player->is_dead = true;
    player->depth = 30;
    player->exp = 120;
    player->max_exp = 500;
    player->au = 77;
    player->total_winner = (mode == 11);
    my_strcpy(player->died_from, mode == 13 ? "Retiring" : "a cruel test",
        sizeof(player->died_from));
    if (mode == 12) player->noscore |= NOSCORE_WIZARD;
    if (mode == 14) player->opts.opt[OPT_score_hear] = true;

    char scores_path[1024];
    path_build(scores_path, sizeof(scores_path), ANGBAND_DIR_SCORES, "scores.raw");
    file_delete(scores_path);
    /* There is no dungeon at birth, so the view updates must stay off. */
    character_generated = false;
    death_knowledge(player);

    printf("%d\t%d\t%d\t%d\t", mode, player->obj_k->to_a, player->obj_k->to_h,
        player->obj_k->to_d);
    for (size_t i = 0; i < OF_SIZE; ++i) printf("%02x", player->obj_k->flags[i]);
    for (struct object *obj = player->gear; obj; obj = obj->next) item(obj);
    item(stored);
    struct history_info *entries;
    size_t count = history_get_list(player, &entries);
    printf("\t%zu", count);
    for (size_t i = 0; i < count; ++i) {
        putchar(':');
        for (size_t j = 0; j < HIST_SIZE; ++j) printf("%02x", entries[i].type[j]);
    }
    printf("\t%d\t%ld\t%d\t%ld\t%s", player->depth, (long)player->exp, player->lev,
        (long)player->au, player->died_from);
    struct high_score scores[MAX_HISCORES];
    size_t n = highscore_read(scores, N_ELEMENTS(scores));
    printf("\t%zu", n);
    for (size_t i = 0; i < n; ++i)
        printf("|%s|%s|%s|%s|%s|%s|%s", scores[i].pts, scores[i].gold,
            scores[i].cur_lev, scores[i].cur_dun, scores[i].max_lev,
            scores[i].who, scores[i].how);
    tail();
    home->stock = NULL;
    home->stock_num = 0;
}

int main(int argc, char **argv)
{
    if (argc != 3) return 1;
    int mode = atoi(argv[2]);
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    player->opts.opt[OPT_birth_start_kit] = true;
    player->opts.opt[OPT_birth_know_runes] = false;
    player->opts.opt[OPT_birth_know_flavors] = false;
    Rand_state_init(17);
    Rand_quick = false;
    if (!player_make_simple(NULL, NULL, "M6Fixture")) return 2;
    struct object *weapon = equipped_item_by_slot_name(player, "weapon");
    if (!weapon) return 3;

    player->upkeep->update = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;

    if (mode < 10) autoinscribe(mode, weapon);
    else die(mode);
    cleanup_angband();
    return 0;
}
