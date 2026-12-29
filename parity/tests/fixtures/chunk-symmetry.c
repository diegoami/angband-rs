#include "angband.h"
#include "generate.h"

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	const int dimensions[][2] = { { 1, 1 }, { 1, 5 }, { 5, 1 }, { 3, 5 }, { 4, 4 } };
	const struct loc translations[] = { { 0, 0 }, { 6, -7 } };
	puts("height\twidth\tx\ty\tdx\tdy\tturns\treflect\tout_x\tout_y");
	for (size_t s = 0; s < N_ELEMENTS(dimensions); s++) {
		int height = dimensions[s][0];
		int width = dimensions[s][1];
		for (int y = 0; y < height; y++) {
			for (int x = 0; x < width; x++) {
				for (int turns = -1; turns <= 5; turns++) {
					for (int reflect = 0; reflect <= 1; reflect++) {
						for (size_t t = 0; t < N_ELEMENTS(translations); t++) {
							struct loc grid = loc(x, y);
							struct loc offset = translations[t];
							symmetry_transform(&grid, offset.y, offset.x, height, width, turns, reflect);
							printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", height, width,
								x, y, offset.x, offset.y, turns, reflect, grid.x, grid.y);
						}
					}
				}
			}
		}
	}
	return 0;
}
