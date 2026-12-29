#include "angband.h"
#include "generate.h"
#include "init.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	init_file_paths("./lib/", "./lib/", argv[1]);
	init_angband();
	puts("index\tname\tlookup");
	for (int index = -1; index <= z_info->profile_max; index++) {
		const char *name = get_level_profile_name_from_index(index);
		if (name) {
			printf("%d\t%s\t%d\n", index, name,
				get_level_profile_index_from_name(name));
		} else {
			printf("%d\t\t-1\n", index);
		}
	}
	printf("-1\tTown\t%d\n", get_level_profile_index_from_name("Town"));
	printf("-1\tunknown-profile\t%d\n",
		get_level_profile_index_from_name("unknown-profile"));
	cleanup_angband();
	return 0;
}
