#include "angband.h"
#include "player-attack.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	const int hits[] = { -20, 0, 8, 9, 10, 26, 75, 120, 400 };
	const int armors[] = { -45, -1, 0, 1, 4, 12, 14, 30, 94, 210, 499 };
	puts("to_hit\tac\tnumerator\tdenominator\thit\tnext_draw");
	Rand_state_init(17);
	Rand_quick = false;
	for (size_t i = 0; i < N_ELEMENTS(hits); i++) {
		for (size_t j = 0; j < N_ELEMENTS(armors); j++) {
			random_chance chance;
			hit_chance(&chance, hits[i], armors[j]);
			bool hit = test_hit(hits[i], armors[j]);
			printf("%d\t%d\t%d\t%d\t%d\t%d\n", hits[i], armors[j],
				chance.numerator, chance.denominator, hit, randint0(10000));
		}
	}
	return 0;
}
