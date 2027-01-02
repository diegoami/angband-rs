#include "angband.h"
#include "init.h"
#include "monster.h"
#include "z-color.h"
#include "z-textblock.h"
#include <locale.h>

static void capture(int r_idx, const struct monster_race *race)
{
	textblock *tb = textblock_new();
	char mbbuf[MB_LEN_MAX + 1];
	int n_mbbuf;

	/* PINNED HEADER */

	printf("%d\t", r_idx);
	const wchar_t *text = textblock_text(tb);
	mbstate_t state = { 0 };
	for (size_t i = 0; text[i]; i++) {
		size_t length = wcrtomb(mbbuf, text[i], &state);
		if (length == (size_t)-1) quit("Invalid header text");
		for (size_t j = 0; j < length; j++)
			printf("%02x", (unsigned)(unsigned char)mbbuf[j]);
	}
	putchar('\n');
	textblock_free(tb);
}

int main(int argc, char **argv)
{
	if (argc != 2 || !setlocale(LC_ALL, "C.UTF-8")) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	for (int i = 1; i < z_info->r_max; i++)
		if (r_info[i].name) capture(i, &r_info[i]);
	struct monster_race race = { 0 };
	race.name = "Fixture";
	race.speed = 109;
	race.d_attr = COLOUR_RED;
	race.d_char = 0x03a9;
	rf_on(race.flags, RF_UNIQUE);
	rf_on(race.flags, RF_QUESTOR);
	capture(-1, &race);
	race.d_char = -1;
	capture(-2, &race);
	cleanup_angband();
	return 0;
}
