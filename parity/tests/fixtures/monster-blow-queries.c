#include "angband.h"
#include "init.h"
#include "mon-attack.h"
#include "mon-blows.h"
#include "monster.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	puts("index\tname\tlower_lookup\tlevel\tbase_hit");
	const int levels[] = { -5, 0, 1, 13, 99 };
	for (int i = 1; i < z_info->blow_effects_max; i++) {
		const struct blow_effect *effect = &blow_effects[i];
		if (!effect->name) continue;
		char key[80];
		my_strcpy(key, effect->name, sizeof(key));
		for (size_t j = 0; key[j]; j++) key[j] = tolower((unsigned char)key[j]);
		for (size_t j = 0; j < N_ELEMENTS(levels); j++) {
			struct monster_race race = { .level = levels[j] };
			printf("%d\t%s\t%d\t%d\t%d\n", i, effect->name, blow_index(key),
				levels[j], chance_of_monster_hit_base(&race, effect));
		}
	}
	cleanup_angband();
	return 0;
}
