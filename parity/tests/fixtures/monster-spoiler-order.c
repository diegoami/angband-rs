#include "angband.h"
#include "init.h"
#include "monster.h"
#include "ui-knowledge.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	uint16_t *order = mem_zalloc(z_info->r_max * sizeof(*order));
	size_t count = 0;
	for (uint16_t i = 1; i < z_info->r_max; i++) {
		if (r_info[i].name) order[count++] = i;
	}
	sort(order, count, sizeof(*order), cmp_monsters);
	puts("index\tlevel\texperience");
	for (size_t i = 0; i < count; i++) {
		const struct monster_race *race = &r_info[order[i]];
		printf("%u\t%d\t%ld\n", order[i], race->level, (long)race->mexp);
	}
	mem_free(order);
	cleanup_angband();
	return 0;
}
