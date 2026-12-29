#include "angband.h"
#include "player.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	const char *names[] = { NULL, "", "Arden", "Arden II", "Arden iv", "Arden XLVII",
		"Arden ", "Léa D", " IV", "a-b/c!", "two words 9" };
	const size_t limits[] = { 0, 1, 6, 9, 23 };
	puts("name\tlimit\tstrip_suffix\tbytes_hex");
	for (size_t i = 0; i < N_ELEMENTS(names); i++) {
		for (size_t j = 0; j < N_ELEMENTS(limits); j++) {
			for (int strip = 0; strip < 2; strip++) {
				char out[24];
				memset(out, '!', sizeof(out));
				player_safe_name(out, limits[j], names[i], strip);
				printf("%zu\t%zu\t%d\t", i, limits[j], strip);
				for (size_t k = 0; k < sizeof(out); k++) printf("%02x", (unsigned char)out[k]);
				putchar('\n');
			}
		}
	}
	return 0;
}
