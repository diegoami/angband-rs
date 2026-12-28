/* Independent synthetic inputs to the pinned oracle's player dump writer. */
#include "angband.h"
#include "init.h"
#include "mon-make.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "player-calcs.h"
#include "player-history.h"
#include "player-timed.h"

static const char *output_path;
static int player_dump_sequence;

static FILE *numbered_dump(const char *stem, int *sequence) {
    FILE *out = fopen(output_path, "w");
    if (!out) quit("Cannot open the synthetic player snapshot");
    return out;
}

static void oracle_fail(const char *message) {
    quit(message);
}

static void dump_player_command(void);

int main(int argc, char **argv) {
    if (argc != 3) return 1;
    output_path = argv[2];
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();

    struct player_race race = { .name = "Fixture race" };
    struct player_class cls = { .name = "Fixture class", .magic = { .total_spells = 2 } };
    struct player_shape shape = { .name = "Fixture shape" };
    struct monster_race quest_race = { .name = "Fixture rival", .ridx = 73 };
    struct monster health_target = { .midx = 18 };
    struct object_kind staff = { .name = "fixture staff", .kidx = 543 };
    struct object carried = { .kind = &staff, .tval = 22, .sval = 3, .number = 4, .pval = 9 };
    struct object worn = { .tval = 13, .sval = 2, .number = 1, .timeout = 80 };
    struct object known = { .kind = &staff, .tval = 22, .sval = 3, .number = 4, .pval = 2 };
    struct object floor = { .oidx = 43 };
    bool brands[z_info->brand_max], slays[z_info->slay_max];
    struct curse_data curse_knowledge[z_info->curse_max];
    memset(brands, 0, sizeof(brands));
    memset(slays, 0, sizeof(slays));
    memset(curse_knowledge, 0, sizeof(curse_knowledge));
    struct object learned = { .ac = 1, .to_a = 1, .to_d = -3, .dd = 1, .ds = 1,
        .brands = brands, .slays = slays, .curses = curse_knowledge };
    struct equip_slot slots[] = { { .type = 6, .name = "fixture slot", .obj = &worn } };
    struct object *inventory[] = { &carried, NULL, NULL };
    struct object *quiver[] = { &worn };
    struct quest quests[] = {
        { .index = 4, .name = "Fixture objective", .level = 21, .race = &quest_race, .cur_num = 2, .max_num = 3 },
        { .index = 9, .max_num = 1 },
    };
    struct history_info history[] = {
        { .dlev = 12, .clev = 5, .a_idx = 7, .turn = 319, .event = "Fixture\tentry" },
    };
    int16_t timed[TMD_MAX] = { [0] = 11, [TMD_MAX - 1] = 19 };
    uint8_t spell_flags[] = { 1, 0 };
    uint8_t spell_order[] = { 0, 99 };
    int16_t steps[] = { 1, 6 };
    struct player_upkeep upkeep = {
        .playing = true, .dropping = true, .energy_use = 100, .new_spells = 2,
        .health_who = &health_target, .monster_race = &quest_race,
        .object = &floor, .object_kind = &staff, .notice = 3, .update = 32,
        .redraw = 262144, .create_down_stair = true, .running = 3,
        .running_firststep = true, .total_weight = 44, .inven_cnt = 1,
        .equip_cnt = 1, .quiver_cnt = 1, .recharge_pow = 5, .step_count = 2,
        .steps = steps, .inven = inventory, .quiver = quiver, .path_dest = { .x = 7, .y = 9 },
    };
    struct player sample = {
        .race = &race, .class = &cls, .shape = &shape, .grid = { .x = 4, .y = 2 },
        .old_grid = { .x = -1, .y = 1 }, .hitdie = 9, .expfact = 105, .age = 23,
        .ht = 52, .wt = 144, .au = 87, .max_depth = 3, .recall_depth = 2, .depth = 1,
        .max_lev = 5, .lev = 5, .max_exp = 512, .exp = 489, .exp_frac = 127,
        .mhp = 47, .chp = 31, .chp_frac = 256, .msp = 18, .csp = 5, .csp_frac = 37,
        .stat_max = { 18, 19, 20, 21, 22 }, .stat_cur = { 17, 18, 17, 20, 21 },
        .stat_map = { 1, 3, 0, 2, 4 }, .stat_birth = { 14, 14, 14, 16, 16 },
        .timed = timed, .word_recall = 3, .energy = 90, .total_energy = 412,
        .resting_turn = 2, .food = 8888, .unignoring = 1, .noise_grid = { .x = 7, .y = 6 },
        .noise_falloff = 3, .spell_flags = spell_flags, .spell_order = spell_order,
        .full_name = "Fixture \"A\"", .died_from = "none\\yet", .history = "Fixture\n\303\251",
        .quests = quests, .noscore = 7, .wizard = true,
        .player_hp = { 9, 14, 23, 31, 47 }, .au_birth = 600, .ht_birth = 50, .wt_birth = 140,
        .opts = { .hitpoint_warn = 4, .lazymove_delay = 1, .delay_factor = 2, .name_suffix = 3 },
        .hist = { .entries = history, .next = 1, .length = 1 },
        .body = { .name = "fixture body", .count = 1, .slots = slots },
        .gear = &carried, .gear_k = &known, .obj_k = &learned, .upkeep = &upkeep,
    };
    carried.next = &worn;
    history[0].type[0] = 0x81;
    sample.opts.opt[0] = true;
    sample.state.speed = 111;
    sample.state.num_blows = 200;
    sample.state.stat_ind[2] = 9;
    sample.state.skills[1] = 26;
    sample.state.heavy_wield = true;
    sample.state.flags[0] = 0x12;
    sample.state.flags[OF_SIZE - 1] = 0xa5;
    sample.state.pflags[0] = 0x89;
    sample.state.el_info[1].res_level = -1;
    sample.state.el_info[1].flags = 5;
    sample.known_state.speed = 108;
    sample.known_state.to_h = -4;
    sample.known_state.stat_top[3] = 22;
    learned.modifiers[2] = 1;
    learned.el_info[0].res_level = 1;
    learned.el_info[0].flags = 2;
    z_info->pack_size = 2;
    z_info->quiver_size = 1;
    z_info->quest_max = 2;
    player = &sample;
    dump_player_command();
    return 0;
}
