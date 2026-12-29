#include "angband.h"
#include "cmd-core.h"
#include "init.h"
#include "player.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	puts("step\tread_before\trequested\tread_after\tredraw\tcanceled\tcancel_redraw");
	for (int step = 0; step < 42; step++) {
		struct command cmd = { .code = CMD_NULL, .nrepeats = step + 3 };
		if (cmdq_push_copy(&cmd)) return 2;
		cmdq_flush();
		int before = cmd_get_nrepeats();
		int requested = (step % 5 - 2) * 7;
		player->upkeep->redraw = 1;
		cmd_set_repeat(requested);
		int after = cmd_get_nrepeats();
		unsigned redraw = player->upkeep->redraw;
		player->upkeep->redraw = 1;
		cmd_cancel_repeat();
		printf("%d\t%d\t%d\t%d\t%u\t%d\t%u\n", step, before, requested,
			after, redraw, cmd_get_nrepeats(), (unsigned)player->upkeep->redraw);
	}
	cleanup_angband();
	return 0;
}
