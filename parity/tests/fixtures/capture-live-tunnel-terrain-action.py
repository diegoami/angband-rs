#!/usr/bin/env python3
"""Capture the pinned terrain-only tunnel action in the upstream digging test."""

import argparse
from pathlib import Path
import runpy
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[3]

CHECKPOINT = r'''
static void checkpoint(const char *phase, struct loc grid)
{
    const struct object *item = square_object(cave, grid);
    const struct object *weapon = equipped_item_by_slot_name(player, "weapon");
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32 "\t%s\n",
        phase, square(cave, grid)->feat, square(player->cave, grid)->feat,
        player->chp, player->chp_frac, player->csp, player->csp_frac,
        weapon ? (int)weapon->kind->kidx : 0, weapon ? weapon->number : 0,
        item ? (int)item->kind->kidx : 0, item ? item->pval : 0,
        item ? item->origin : 0, player->upkeep->energy_use,
        player->upkeep->update, player->upkeep->redraw, Rand_value,
        messages_num() ? message_str(0) : "");
}
'''

MAIN = r'''
int main(int argc, char **argv)
{
    static const int features[] = { FEAT_GRANITE, FEAT_MAGMA_K, FEAT_RUBBLE,
        FEAT_RUBBLE, FEAT_PERM, FEAT_RUBBLE, FEAT_RUBBLE, FEAT_MAGMA_K, FEAT_RUBBLE };
    static const int depths[] = { 0, 30, 0, 30, 30, 0, 30, 30, 0 };
    static const uint32_t seeds[] = { 7693, 7693, 66, 66, 17, 3053, 3053, 1134, 66 };
    if (argc != 3) return 1;
    size_t index = (size_t)atoi(argv[2]);
    if (index >= N_ELEMENTS(features)) return 2;
    capture_user = argv[1];
    capture_seed = seeds[index] * UINT32_C(1103515245) + UINT32_C(12345);
    capture_feat = features[index];
    capture_depth = depths[index];
    capture_night = index == 8;
    if (setup_tests(NULL)) return 3;
    printf("case\t%zu\t%d\t%d\t%" PRIu32 "\n", index, capture_feat, capture_depth, capture_seed);
    int result = test_autoswap_side_effects(NULL);
    if (teardown_tests(NULL)) return 4;
    return result;
}
'''


def capture(build: Path) -> bytes:
    build_probe = runpy.run_path(ROOT / "frontends/headless/tests/fixtures/capture-player-dump.py")["build_probe"]
    src = ROOT / "engine/angband/src"
    dig = (src / "tests/player/digging.c").read_text()
    utilities = (src / "tests/test-utils.c").read_text()
    arena = utilities[utilities.index("struct chunk *t_build_arena("):utilities.index("struct monster *t_add_monster(")]
    commands = (src / "cmd-cave.c").read_text()
    tunnel = commands[commands.index("static bool do_cmd_tunnel_test("):commands.index("void do_cmd_tunnel(")]
    preamble = '''#include "angband.h"
#include "generate.h"
#include "message.h"
#include "obj-ignore.h"
#include "player-calcs.h"
#include "z-rand.h"
#include <inttypes.h>
static const char *capture_user;
static uint32_t capture_seed;
static int capture_feat, capture_depth;
static bool capture_night;
'''
    dig = dig.replace("static struct object *setup_object(",
                      "#undef eq\n#define eq(a, b) do { if ((a) != (b)) return 11; } while (0)\n"
                      "#undef ok\n#define ok return 0\n" + CHECKPOINT + "\nstatic struct object *setup_object(", 1)
    dig = dig.replace('\tset_file_paths();\n\tinit_angband();', '''	init_file_paths("./lib/", "./lib/", capture_user);
	if (!dir_create(ANGBAND_DIR_USER)) return 1;
	init_angband();
	Rand_state_init(23063);
	Rand_value = 23063;
	Rand_quick = true;''', 1)
    dig = dig.replace('square_set_feat(cave, loc(4, 4), FEAT_GRANITE);', '''cave->depth = player->depth = capture_depth;
	square_set_feat(cave, loc(4, 4), capture_feat);''', 1)
    dig = dig.replace("static int test_autoswap_side_effects(", tunnel + "static int test_autoswap_side_effects(", 1)
    dig = dig.replace('''	cmdq_push(CMD_TUNNEL);
	cmd_set_arg_direction(cmdq_peek(), "direction", 4);
	cmdq_execute(CTX_GAME);''', '''	if (capture_night) turn = 5 * z_info->day_length;
	Rand_quick = true;
	Rand_value = capture_seed;
	checkpoint("before", loc(4, 4));
	printf("repeat\\t%d\\n", do_cmd_tunnel_aux(loc(4, 4)));
	checkpoint("after-tunnel", loc(4, 4));
	if (capture_night) {
		printf("glow\\t%d\\n", square_isglow(cave, loc(4, 4)));
	}''', 1)
    dig = dig.replace('(void)find_path(player, player->grid, loc(7, 7), NULL);',
                      '(void)find_path(player, player->grid, loc(7, 7), NULL);\n\tcheckpoint("after-path", loc(4, 4));', 1)
    with build_probe(build, preamble + dig + arena + MAIN) as (probe, user):
        return b"".join(subprocess.check_output([probe, user, str(i)], cwd=build / "game", timeout=30)
                        for i in range(9))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="CMake build with oracle-test-player-calc-inventory built")
    sys.stdout.buffer.write(capture(parser.parse_args().build.resolve()))
