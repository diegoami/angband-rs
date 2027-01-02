#include "angband.h"
#include "mon-lore.h"
#include "player.h"
#include "z-textblock.h"

static void capture(int history, int sex, bool unique, bool dead,
        int deaths, int own_kills, int all_kills, int level, int depth,
        long experience, int rarity)
{
    struct monster_race race = { 0 };
    struct monster_lore lore = { 0 };
    struct player character = { 0 };
    bitflag flags[RF_SIZE] = { 0 };
    textblock *tb = textblock_new();

    player = &character;
    player->lev = level;
    race.max_num = dead ? 0 : 1;
    race.level = depth;
    race.mexp = experience;
    race.rarity = rarity;
    lore.deaths = deaths;
    lore.pkills = own_kills;
    lore.tkills = all_kills;
    if (unique) rf_on(flags, RF_UNIQUE);
    if (sex & 1) rf_on(race.flags, RF_MALE);
    if (sex & 2) rf_on(race.flags, RF_FEMALE);

    if (history) lore_append_kills(tb, &race, &lore, flags);
    else lore_append_exp(tb, &race, &lore, flags);

    const wchar_t *text = textblock_text(tb);
    const uint8_t *attrs = textblock_attrs(tb);
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%ld\t%d\t",
        history, sex, unique, dead, deaths, own_kills, all_kills,
        level, depth, experience, rarity);
    if (!text[0]) putchar('-');
    for (size_t i = 0; text[i]; i++) printf("%02x", (unsigned)text[i]);
    putchar('\t');
    if (!text[0]) putchar('-');
    for (size_t i = 0; text[i]; i++) printf("%02x", (unsigned)attrs[i]);
    putchar('\n');
    textblock_free(tb);
    player = NULL;
}

int main(void)
{
    puts("history\tsex\tunique\tdead\tdeaths\town_kills\tall_kills\tlevel\tdepth\texperience\trarity\ttext_hex\tattrs_hex");
    for (int sex = 0; sex < 4; sex++) {
        for (int deaths = 0; deaths < 3; deaths++) {
            for (int state = 0; state < 2; state++) {
                capture(1, sex, true, state, deaths, 0, 0, 1, 0, 0, 1);
            }
            capture(1, sex, false, false, deaths, 0, 0, 1, 0, 0, 1);
            capture(1, sex, false, false, deaths, 0, 7, 1, 0, 0, 1);
            capture(1, sex, false, false, deaths, 4, 7, 1, 0, 0, 1);
        }
    }
    for (int level = 1; level <= 50; level++) {
        capture(0, 0, level % 2, false, 0, 0, 0, level, 31, 123456, 1);
    }
    capture(0, 0, false, false, 0, 0, 0, 1, 1, 1, 1);
    capture(0, 0, false, false, 0, 0, 0, 8, 0, 123, 1);
    capture(0, 0, true, false, 0, 0, 0, 3, 10, 123, 0);
    return 0;
}
