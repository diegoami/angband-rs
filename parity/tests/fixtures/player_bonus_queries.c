/* Synthetic input states for the pinned bonus calculator. */
#include <stdio.h>
#include <string.h>

#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-gear.h"
#include "obj-tval.h"
#include "player-calcs.h"
#include "player-timed.h"

static void report(const char *label, const struct player *p,
                   const struct player_state *s)
{
    size_t i;
    printf("player-bonus %s-combat %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
           label, s->ac, s->to_a, s->to_h, s->to_d, s->dam_red, s->speed,
           s->num_blows, s->num_shots, s->num_moves, s->ammo_mult, s->ammo_tval,
           s->heavy_wield, s->heavy_shoot, s->bless_wield);
    printf("player-bonus %s-other %d %d %d %d %d %u %u %u %d\n",
           label, s->see_infra, s->cur_light, s->cumber_armor, p->msp, p->csp,
           p->csp_frac, p->upkeep->update, p->upkeep->redraw, p->timed[TMD_FASTCAST]);
    printf("player-bonus %s-stats", label);
    for (i = 0; i < STAT_MAX; ++i) printf(" %d", s->stat_add[i]);
    for (i = 0; i < STAT_MAX; ++i) printf(" %d", s->stat_ind[i]);
    for (i = 0; i < STAT_MAX; ++i) printf(" %d", s->stat_use[i]);
    for (i = 0; i < STAT_MAX; ++i) printf(" %d", s->stat_top[i]);
    printf("\nplayer-bonus %s-skills", label);
    for (i = 0; i < SKILL_MAX; ++i) printf(" %d", s->skills[i]);
    printf("\nplayer-bonus %s-elements", label);
    for (i = 0; i < ELEM_MAX; ++i) printf(" %d %u", s->el_info[i].res_level, s->el_info[i].flags);
    printf("\nplayer-bonus %s-flags", label);
    for (i = 0; i < OF_SIZE; ++i) printf(" %u", s->flags[i]);
    for (i = 0; i < PF_SIZE; ++i) printf(" %u", s->pflags[i]);
    printf("\n");
}

static void bonus_case(const char *label)
{
    struct magic_realm first = { .name = "first", .stat = STAT_INT };
    struct magic_realm second = { .name = "second", .stat = STAT_WIS };
    struct class_book books[] = { { .realm = &first }, { .realm = &second }, { .realm = &first } };
    struct player_race race = {
        .infra = 2,
        .r_adj = { 1, 0, 0, 0, 0 },
        .r_skills = { 13, 17, 26, 19, 11, 3, 21, 17, 15, 2 }
    };
    struct player_class class = {
        .max_attacks = 5, .min_weight = 30, .att_multiply = 4,
        .c_adj = { 0, 1, 0, 0, 0 },
        .c_skills = { 4, 3, 11, 8, 4, 2, 12, 9, 6, 3 },
        .x_skills = { 3, 2, 4, 3, 2, 1, 4, 3, 2, 1 },
        .magic = {
            .total_spells = 1, .spell_first = 5, .spell_weight = 70,
            .num_books = 3, .books = books
        }
    };
    struct player_shape shape = {
        .to_a = -2, .to_h = 1, .to_d = 3, .skills = { [SKILL_STEALTH] = 5 },
        .modifiers = { [OBJ_MOD_STR] = 1, [OBJ_MOD_SPEED] = 2, [OBJ_MOD_DAM_RED] = 3, [OBJ_MOD_MOVES] = 1 }
    };
    struct object_kind bow_kind = { 0 };
    struct object weapon_known = { 0 }, bow_known = { 0 }, light_known = { 0 };
    struct object armor_known = { .to_a = 5 }, ring_known = { .to_d = 1 };
    struct object curse_known = { .to_h = 1 };
    struct object curse = {
        .known = &curse_known, .to_a = -1, .to_h = -8, .to_d = -3,
        .modifiers = { [OBJ_MOD_CON] = -2, [OBJ_MOD_TUNNEL] = -1 }
    };
    struct curse curse_records[] = { { 0 }, { .obj = &curse } };
    struct curse_data instances[] = { { 0 }, { .power = 20 } };
    struct object weapon = {
        .tval = TV_HAFTED, .weight = 85, .known = &weapon_known,
        .modifiers = { [OBJ_MOD_BLOWS] = 1 }
    };
    struct object bow = { .tval = TV_BOW, .pval = 3, .weight = 90, .kind = &bow_kind, .known = &bow_known };
    struct object ring = {
        .tval = TV_RING, .known = &ring_known, .to_h = 9, .to_d = 2, .to_a = 4, .curses = instances,
        .modifiers = {
            [OBJ_MOD_STR] = 2, [OBJ_MOD_WIS] = 1, [OBJ_MOD_SEARCH] = 3, [OBJ_MOD_DAM_RED] = 1,
            [OBJ_MOD_SPEED] = 1, [OBJ_MOD_MIGHT] = 1, [OBJ_MOD_SHOTS] = 4, [OBJ_MOD_LIGHT] = 1
        }
    };
    struct object armor = { .tval = TV_SOFT_ARMOR, .weight = 150, .ac = 12, .to_a = 5, .known = &armor_known };
    struct object light = {
        .tval = TV_LIGHT, .timeout = 10, .known = &light_known, .modifiers = { [OBJ_MOD_LIGHT] = 2 }
    };
    struct equip_slot slots[] = {
        { .type = EQUIP_WEAPON, .name = "weapon", .obj = &weapon },
        { .type = EQUIP_BOW, .name = "shooting", .obj = &bow },
        { .type = EQUIP_RING, .name = "ring", .obj = &ring },
        { .type = EQUIP_BODY_ARMOR, .name = "armor", .obj = &armor },
        { .type = EQUIP_LIGHT, .name = "light", .obj = &light }
    };
    struct object knowledge = { 0 };
    struct player_upkeep upkeep = { .total_weight = 1600 };
    int16_t timed[TMD_MAX] = {
        [TMD_FOOD] = 3500, [TMD_STUN] = 72, [TMD_FASTCAST] = 8, [TMD_BLESSED] = 9,
        [TMD_HERO] = 16, [TMD_SHERO] = 7, [TMD_FAST] = 4, [TMD_STONESKIN] = 5,
        [TMD_OPP_ACID] = 4, [TMD_AFRAID] = 3, [TMD_CONFUSED] = 4,
        [TMD_POISONED] = 1, [TMD_BLOODLUST] = 27, [TMD_STEALTH] = 4
    };
    struct player local = {
        .race = &race, .class = &class, .shape = &shape,
        .lev = 24, .depth = 3, .stat_cur = { 18, 13, 16, 17, 10 }, .stat_max = { 28, 14, 18, 18, 12 },
        .msp = 100, .csp = 90, .csp_frac = 73, .timed = timed,
        .body = { .count = 5, .slots = slots }, .obj_k = &knowledge, .upkeep = &upkeep
    };
    struct player_state state = { 0 };
    struct object candidate_known = { 0 };
    struct object candidate = {
        .tval = TV_DIGGING, .weight = 270, .known = &candidate_known,
        .modifiers = { [OBJ_MOD_TUNNEL] = 2, [OBJ_MOD_LIGHT] = 2, [OBJ_MOD_BLOWS] = 2 }
    };
    bool day = !strcmp(label, "day");
    bool night = !strcmp(label, "night");
    bool heavy = !strcmp(label, "heavy");
    bool update = day || night || heavy;
    size_t i;

    curses = curse_records;
    player = &local;
    character_dungeon = true;
    turn = 0;
    local.state.cur_light = 5;
    for (i = 0; i < OBJ_MOD_MAX; ++i) knowledge.modifiers[i] = 1;
    knowledge.modifiers[OBJ_MOD_SPEED] = 0;
    race.el_info[ELEM_ACID].res_level = -1;
    shape.el_info[ELEM_FIRE].res_level = -1;
    ring.el_info[ELEM_COLD].res_level = 1;
    armor.el_info[ELEM_ACID].res_level = 1;
    curse.el_info[ELEM_COLD].res_level = -1;
    curse.el_info[ELEM_POIS].res_level = 1;
    of_on(race.flags, OF_PROT_CONF);
    pf_on(class.pflags, PF_FAST_SHOT);
    pf_on(class.pflags, PF_BLESS_WEAPON);
    of_on(shape.flags, OF_FREE_ACT);
    pf_on(shape.pflags, PF_UNLIGHT);
    pf_on(shape.pflags, PF_EVIL);
    kf_on(bow_kind.kind_flags, KF_SHOOTS_ARROWS);
    of_on(ring.flags, OF_SEE_INVIS);
    of_on(ring.flags, OF_TELEPATHY);
    of_on(ring_known.flags, OF_SEE_INVIS);
    of_on(light.flags, OF_LIGHT_2);
    of_on(light.flags, OF_LIGHT_3);
    of_on(candidate.flags, OF_DIG_3);

    if (!update) {
        state.stat_ind[STAT_STR] = 3;
        state.stat_ind[STAT_DEX] = -3;
    }
    if (day || night || !strcmp(label, "town-probe")) {
        local.depth = 0;
        character_dungeon = false;
        turn = night ? 100 : 99;
    } else if (!strcmp(label, "hungry")) {
        class.magic.total_spells = 0;
        timed[TMD_FOOD] = 10;
        timed[TMD_STUN] = 10;
    } else if (!strcmp(label, "override")) {
        slots[0].obj = &candidate;
    } else if (heavy) {
        weapon.weight = 570;
        bow.weight = 560;
        light.timeout = 0;
        shape.modifiers[OBJ_MOD_SPEED] = 300;
        timed[TMD_FOOD] = 2000;
    }
    calc_bonuses(&local, &state, !strcmp(label, "known") || !strcmp(label, "override"), update);
    report(label, &local, &state);
    player = NULL;
    curses = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .day_length = 20, .curse_max = 2 };
    static struct timed_grade full = { .name = "Full", .max = 4000 };
    static struct timed_grade fed = { .name = "Fed", .max = 3000, .next = &full };
    static struct timed_grade hungry = { .name = "Hungry", .max = 1000, .next = &fed };
    static struct timed_grade heavy = { .name = "Heavy Stun", .max = 100 };
    static struct timed_grade stun = { .name = "Stun", .max = 50, .next = &heavy };
    const char *cases[] = { "actual", "known", "day", "night", "town-probe", "override", "hungry", "heavy" };
    const int32_t clock[] = { 0, 99, 100, 199, 200, 299, 300 };
    size_t i;

    z_info = &constants;
    for (i = 0; i < TMD_MAX; ++i) {
        timed_effects[i].oflag_dup = OF_NONE;
        timed_effects[i].temp_resist = -1;
    }
    timed_effects[TMD_FOOD].grade = &hungry;
    timed_effects[TMD_STUN].grade = &stun;
    timed_effects[TMD_OPP_ACID].temp_resist = ELEM_ACID;
    timed_effects[TMD_AFRAID].oflag_dup = OF_AFRAID;
    PY_FOOD_HUNGRY = 1000;
    PY_FOOD_FULL = 3000;
    PY_FOOD_MAX = 4000;
    for (i = 0; i < sizeof(cases) / sizeof(*cases); ++i) bonus_case(cases[i]);
    printf("player-bonus clock-day");
    for (i = 0; i < sizeof(clock) / sizeof(*clock); ++i) {
        turn = clock[i];
        printf(" %d", is_daytime());
    }
    printf("\n");
    return 0;
}
