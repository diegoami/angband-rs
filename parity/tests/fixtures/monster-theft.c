#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-lore.h"
#include "mon-make.h"
#include "mon-msg.h"
#include "mon-util.h"
#include "object.h"
#include "obj-gear.h"
#include "obj-ignore.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "player-birth.h"
#include "player-timed.h"
#include "z-rand.h"

#define SIDE 40

static struct monster *add_monster(int midx, const char *name, struct loc grid)
{
    struct monster *mon = cave_monster(cave, midx);
    memset(mon, 0, sizeof(*mon));
    mon->race = lookup_monster(name);
    if (!mon->race) exit(5);
    mon->midx = midx;
    mon->grid = grid;
    mon->hp = mon->maxhp = 20;
    mon->mspeed = mon->race->speed;
    cave->squares[grid.y][grid.x].mon = midx;
    cave->mon_max = midx + 1;
    cave->mon_cnt++;
    return mon;
}

static struct object *give(struct monster *mon, int tval, const char *name, int number)
{
    struct object *obj = object_new();
    struct object_kind *kind = lookup_kind(tval, lookup_sval(tval, name));
    if (!kind) exit(6);
    object_prep(obj, kind, 0, MINIMISE);
    obj->number = number;
    obj->origin_race = mon->race;
    obj->held_m_idx = mon->midx;
    list_object(cave, obj);
    pile_insert_end(&mon->held_obj, obj);
    return obj;
}

static void held(const char *label, const struct object *obj)
{
    printf("\t%s", label);
    for (; obj; obj = obj->next)
        printf(",%d:%d:%d:%d", obj->oidx, obj->tval, obj->number, obj->held_m_idx);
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

    cave = cave_new(SIDE, SIDE);
    player->cave = cave_new(SIDE, SIDE);
    for (int y = 0; y < SIDE; ++y)
        for (int x = 0; x < SIDE; ++x) {
            bool edge = !y || !x || y == SIDE - 1 || x == SIDE - 1;
            cave->squares[y][x].feat = edge ? FEAT_PERM : FEAT_FLOOR;
        }
    cave->depth = player->depth = 1;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    struct monster *victim = add_monster(1,
        mode == 4 || mode == 5 ? "cave orc" : "kobold", loc(21, 20));
    struct monster *thief = add_monster(2, "squint-eyed rogue", loc(22, 20));
    if (mode != 0 && mode != 10) {
        if (mode == 2) {
            struct object *gold = give(victim, TV_GOLD, "copper", 1);
            gold->pval = 50;
        } else {
            struct object *obj = give(victim, TV_FOOD, "Ration of Food", 2);
            if (mode == 3) {
                obj->kind->aware = true;
                obj->kind->ignore |= IGNORE_IF_AWARE;
            }
            if (mode == 13) {
                obj->slays = mem_zalloc(z_info->slay_max * sizeof(*obj->slays));
                for (int i = 1; i < z_info->slay_max; ++i) obj->slays[i] = true;
            }
        }
    }
    if (mode == 12) give(thief, TV_FOOD, "Ration of Food", 1);

    player->state.skills[SKILL_STEALTH] = mode == 5 ? -10 : mode == 4 ? 12 : 30;
    player->au = 100;
    if (mode == 6) player->timed[TMD_ATT_RUN] = 10;
    if (mode == 7) player->timed[TMD_BLIND] = 5;
    victim->m_timed[MON_TMD_SLEEP] = 100;

    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;
    steal_monster_item(victim, mode >= 10 ? thief->midx : -1);
    show_monster_messages();

    printf("%d\t%d\t%d", mode, (int)player->au,
        get_lore(victim->race)->thefts);
    printf("\tpack");
    for (struct object *obj = player->gear; obj; obj = obj->next)
        printf(",%d:%d", obj->tval, obj->number);
    held("victim", victim->held_obj);
    held("thief", thief->held_obj);
    printf("\tlisted");
    for (int i = 1; i < cave->obj_max; ++i)
        if (cave->objects[i])
            printf(",%d:%d:%d", i, cave->objects[i]->tval, cave->objects[i]->number);
    printf("\t%d\t%d\t%d,%d\t%d\t%d\t%u", victim->m_timed[MON_TMD_SLEEP],
        mflag_has(victim->mflag, MFLAG_AWARE), player->grid.x, player->grid.y,
        player->timed[TMD_ATT_RUN], randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
