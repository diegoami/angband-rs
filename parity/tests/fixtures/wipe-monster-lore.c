#include "angband.h"
#include "init.h"
#include "mon-lore.h"

static struct angband_constants bounds;

static bool is_zero(const void *memory, size_t size)
{
    const unsigned char *bytes = memory;
    for (size_t i = 0; i < size; i++) {
        if (bytes[i] != 0) return false;
    }
    return true;
}

static void sample(const char *label, unsigned count, bool populated, bool repeat)
{
    struct monster_lore lore, original_peer, peer;
    struct monster_race race = { .ridx = 4 };
    struct monster_blow *blows = mem_zalloc(MAX(count, 1) * sizeof(*blows));
    bool *known = mem_zalloc(MAX(count, 1) * sizeof(*known));
    memset(&lore, 0, sizeof(lore));
    memset(&peer, 0, sizeof(peer));
    peer.ridx = 6;
    peer.sights = 98;
    peer.all_known = true;
    memcpy(&original_peer, &peer, sizeof(peer));
    lore.blows = blows;
    lore.blow_known = known;
    bounds.mon_blows_max = count;
    if (populated) {
        lore.ridx = 4;
        lore.sights = 7;
        lore.deaths = 4;
        lore.pkills = 5;
        lore.thefts = 2;
        lore.tkills = 70;
        lore.wake = 14;
        lore.ignore = 11;
        lore.drop_gold = 6;
        lore.drop_item = 4;
        lore.cast_innate = 12;
        lore.cast_spell = 3;
        lore.all_known = lore.armour_known = lore.drop_known = true;
        lore.sleep_known = lore.spell_freq_known = lore.innate_freq_known = true;
        memset(lore.flags, 0xff, sizeof(lore.flags));
        memset(lore.spell_flags, 0xff, sizeof(lore.spell_flags));
        for (size_t i = 0; i < count; i++) {
            blows[i].dice.base = i + 1;
            known[i] = true;
        }
        for (int i = 0; i < 2; i++) {
            struct monster_drop *drop = mem_zalloc(sizeof(*drop));
            struct monster_friends *friend = mem_zalloc(sizeof(*friend));
            struct monster_friends_base *base = mem_zalloc(sizeof(*base));
            struct monster_mimic *mimic = mem_zalloc(sizeof(*mimic));
            drop->next = lore.drops;
            friend->next = lore.friends;
            base->next = lore.friends_base;
            mimic->next = lore.mimic_kinds;
            lore.drops = drop;
            lore.friends = friend;
            lore.friends_base = base;
            lore.mimic_kinds = mimic;
        }
    }

    wipe_monster_lore(&lore, &race);
    if (repeat) wipe_monster_lore(&lore, &race);
    bool same_blows = lore.blows == blows;
    bool same_known = lore.blow_known == known;
    lore.blows = NULL;
    lore.blow_known = NULL;
    printf("%s\t%u\t%d\t%d\t%d\t%d\t%d\t%d\n", label, count,
        same_blows, same_known, is_zero(&lore, sizeof(lore)),
        is_zero(blows, count * sizeof(*blows)), is_zero(known, count * sizeof(*known)),
        memcmp(&peer, &original_peer, sizeof(peer)) == 0);
    mem_free(known);
    mem_free(blows);
}

int main(void)
{
    z_info = &bounds;
    puts("case\tblow_count\tstable_blows\tstable_known\tcleared_lore\tcleared_blows\tcleared_known\tpeer_unchanged");
    sample("populated", 3, true, false);
    sample("repeated", 3, true, true);
    sample("empty", 2, false, false);
    sample("no-blows", 0, true, false);
    return 0;
}
