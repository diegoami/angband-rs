#include "angband.h"
#include "cave.h"
#include "cmds.h"
#include "init.h"
#include "message.h"
#include "player.h"

static void emit(int mode, int feeling)
{
	messages_free();
	messages_init();
	OPT(player, birth_feelings) = mode != 0;
	player->depth = mode == 1 ? 0 : 10;
	player->upkeep->running = 3;
	player->upkeep->update = 0;
	cave->feeling = feeling;
	cave->feeling_squares = mode == 2 ? 19 : 20;
	if (mode == 3) do_cmd_feeling();
	else display_feeling(mode == 4);
	const char *message = message_str(0);
	printf("%d\t%d\t%d\t%u\t%s\n", mode, feeling,
		player->upkeep->running, (unsigned)player->upkeep->update,
		*message ? message : "-");
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	cave = cave_new(5, 6);
	z_info->feeling_need = 20;
	puts("mode\tfeeling\trunning\tupdate\tmessage");
	emit(0, 25);
	emit(1, 25);
	for (int value = 0; value < 10; value++) emit(2, value);
	for (int value = 0; value < 110; value++) emit(3, value);
	emit(3, 255);
	for (int value = 0; value < 110; value += 10) emit(4, value);
	cave_free(cave);
	cave = NULL;
	cleanup_angband();
	return 0;
}
