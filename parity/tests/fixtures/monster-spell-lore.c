#include "angband.h"
#include "init.h"
#include "mon-spell.h"
#include "monster.h"

static void capture(int index, int power)
{
	struct monster_race race = { 0 };
	race.spell_power = power;
	const char *text = mon_spell_lore_description(index, &race);
	printf("%d\t%d\t", index, power);
	if (text && *text) {
		for (const unsigned char *p = (const unsigned char *)text; *p; p++)
			printf("%02x", (unsigned)*p);
	} else if (text) {
		putchar('=');
	} else {
		putchar('-');
	}
	putchar('\n');
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	puts("spell\tpower\ttext_hex");
	capture(-1, 0);
	capture(RSF_NONE, 0);
	capture(RSF_MAX, 0);
	for (const struct monster_spell *spell = monster_spells; spell; spell = spell->next) {
		capture(spell->index, INT_MIN);
		for (const struct monster_spell_level *level = spell->level->next;
				level; level = level->next) {
			if (level->power > INT_MIN) capture(spell->index, level->power - 1);
			capture(spell->index, level->power);
		}
		capture(spell->index, INT_MAX);
	}
	cleanup_angband();
	return 0;
}
