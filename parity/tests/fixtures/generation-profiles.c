#undef NDEBUG
#include "angband.h"
#include <assert.h>
#include "game-input.h"
#include "generate.h"
#include "init.h"
#include "player-quest.h"
#include "z-rand.h"

static struct cave_profile *cave_profiles;

/* PINNED_GENERATION_PROFILES */

static struct angband_constants constants;
static int prompt_mode;
static size_t prompt_calls;

static bool profile_prompt(const char *prompt, char *buf, size_t len)
{
    ++prompt_calls;
    assert(streq(prompt, "Profile name (eg classic): "));
    assert(len == 30 && buf[0] == '\0');
    switch (prompt_mode) {
        case 1: my_strcpy(buf, "deep", len); return true;
        case 2: my_strcpy(buf, "Deep", len); return true;
        case 3: my_strcpy(buf, "deep", len); return false;
        default: return true;
    }
}

static void choose(unsigned seed, int depth, int catalog, bool quest, int prompt)
{
    struct cave_profile profiles[] = {
        { .name = "town", .alloc = 0 },
        { .name = "classic", .alloc = 2, .min_level = 1 },
        { .name = "moria", .alloc = -1, .min_level = 10 },
        { .name = "labyrinth", .alloc = -1, .min_level = 13 },
        { .name = "alternate", .alloc = 5, .min_level = 8 },
        { .name = "deep", .alloc = 11, .min_level = 22 },
        { .name = "deep", .alloc = 6, .min_level = 15000 },
    };
    struct quest quests[] = { { .level = quest ? depth : 0 } };
    struct player p = {
        .depth = depth,
        .quests = quests,
        .noscore = NOSCORE_DEBUG | ((prompt > 0) ? NOSCORE_JUMPING : 0)
    };
    const struct cave_profile *profile;
    unsigned next;
    size_t i;

    cave_profiles = profiles;
    constants.profile_max = N_ELEMENTS(profiles);
    if (catalog == 1) {
        profiles[2].alloc = profiles[3].alloc = 0;
    } else if (catalog == 2) {
        profiles[2].alloc = 7;
        profiles[3].alloc = 3;
    } else if (catalog == 3) {
        for (i = 0; i < N_ELEMENTS(profiles); ++i) profiles[i].alloc = 0;
    } else if (catalog == 4) {
        constants.profile_max = 2;
    } else if (catalog == 5) {
        constants.profile_max = 0;
    }
    prompt_mode = prompt;
    prompt_calls = 0;
    get_string_hook = (prompt == 5) ? NULL : profile_prompt;
    Rand_value = seed;
    profile = choose_profile(&p);
    next = randint0(100000);
    printf("%u\t%d\t%d\t%d\t%d\t%td\t%u\t%zu\t%u\n",
        seed, depth, catalog, quest, prompt, profile - profiles, p.noscore, prompt_calls, next);
}

static bool directly_enter(const char *prompt, char *buf, size_t len)
{
    assert(!prompt && streq(buf, "default") && len == 9);
    my_strcpy(buf, "entered", len);
    return true;
}

int main(int argc, char **argv)
{
    static const unsigned seeds[] = { 0, 1, 2, 3, 4, 17, 47, 123, 837, 12345 };
    static const int depths[] = { 0, 7, 8, 9, 10, 12, 13, 21, 22, 39, 40, 105, 15015 };
    static const int prompt_depths[] = { 0, 13, 22, 39 };
    char text[9] = "default";
    size_t i, j;
    int catalog, prompt;
    bool accepted;

    z_info = &constants;
    constants.quest_max = 1;
    Rand_quick = true;
    if (argc > 1) {
        choose(17, streq(argv[1], "missing-town") ? 0 : 13, 5, true, 0);
        return 2;
    }

    for (catalog = 0; catalog < 5; ++catalog)
        for (i = 0; i < N_ELEMENTS(seeds); ++i)
            for (j = 0; j < N_ELEMENTS(depths); ++j)
                choose(seeds[i], depths[j], catalog, false, 0);
    for (i = 0; i < N_ELEMENTS(prompt_depths); ++i)
        for (prompt = 0; prompt < 6; ++prompt) {
            choose(47, prompt_depths[i], 0, true, prompt);
            choose(47, prompt_depths[i], 0, false, prompt);
        }

    get_string_hook = NULL;
    accepted = get_string("Ignored", text, sizeof(text));
    printf("no-hook\t%d\t%s\n", accepted, text);
    get_string_hook = directly_enter;
    accepted = get_string(NULL, text, sizeof(text));
    printf("hook\t%d\t%s\n", accepted, text);
    return 0;
}
