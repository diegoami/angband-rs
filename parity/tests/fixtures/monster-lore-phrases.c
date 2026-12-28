#include "angband.h"
#include "mon-lore.h"
#include "z-textblock.h"

static void capture(int sleep, int hearing, int sex, bool sleep_known,
		int companions, bool group_known)
{
	struct monster_race race = { 0 };
	struct monster_friends friends = { 0 };
	struct monster_friends_base friends_base = { 0 };
	struct monster_lore lore = { 0 };
	bitflag known_flags[RF_SIZE];
	textblock *tb = textblock_new();

	race.sleep = sleep;
	race.hearing = hearing;
	if (sex & 1) rf_on(race.flags, RF_MALE);
	if (sex & 2) rf_on(race.flags, RF_FEMALE);
	if (companions & 1) race.friends = &friends;
	if (companions & 2) race.friends_base = &friends_base;
	rf_on(race.flags, RF_GROUP_AI);
	lore.sleep_known = sleep_known;
	if (group_known) rf_on(lore.flags, RF_GROUP_AI);
	monster_flags_known(&lore, &race, known_flags);

	lore_append_awareness(tb, &race, &lore, known_flags);
	lore_append_friends(tb, &race, &lore, known_flags);
	const wchar_t *text = textblock_text(tb);
	const uint8_t *attrs = textblock_attrs(tb);

	printf("%d\t%d\t%d\t%d\t%d\t%d\t", sleep, hearing, sex, sleep_known,
		companions, group_known);
	if (!text[0]) putchar('-');
	for (size_t i = 0; text[i]; i++) printf("%02x", (unsigned)text[i]);
	putchar('\t');
	if (!text[0]) putchar('-');
	for (size_t i = 0; text[i]; i++) printf("%02x", (unsigned)attrs[i]);
	putchar('\n');
	textblock_free(tb);
}

int main(void)
{
	const int thresholds[] = {200, 95, 75, 45, 25, 10, 5, 3, 1, 0};

	puts("sleep\thearing\tsex\tsleep_known\tcompanions\tgroup_known\ttext_hex\tattrs_hex");
	for (size_t i = 0; i < N_ELEMENTS(thresholds); i++) {
		capture(thresholds[i], 7, i % 4, true, 0, false);
		capture(thresholds[i] + 1, 12, i % 4, true, 0, false);
	}
	capture(-1, 0, 0, true, 0, false);
	for (int sex = 0; sex < 4; sex++) {
		for (int companions = 0; companions < 4; companions++) {
			for (int known = 0; known < 2; known++) {
				capture(50, 25, sex, false, companions, known != 0);
			}
		}
	}
	return 0;
}
