#include "angband.h"
#include "effects.h"
#include "game-input.h"

static int response;
static int calls;
static const char *seen_prompt;
static int seen_first;
static int seen_second;
static int seen_count;
static bool seen_random;

static int choose(const char *prompt, struct effect *effect, int count, bool allow_random)
{
    ++calls;
    seen_prompt = prompt ? prompt : "<null>";
    seen_first = effect ? (int)effect->index : -1;
    seen_second = effect && effect->next ? (int)effect->next->index : -1;
    seen_count = count;
    seen_random = allow_random;
    return response;
}

int main(void)
{
    struct effect last = { .index = EF_WAKE };
    struct effect first = { .index = EF_HEAL_HP, .next = &last };
    const int choices[] = { 0, -2, -1, 0, 1, 7 };
    const struct {
        const char *prompt;
        struct effect *effect;
        int count;
        bool allow_random;
    } cases[] = {
        { NULL, NULL, -1, false },
        { "", NULL, 0, true },
        { "Choose an effect.", &first, -1, true },
        { NULL, &first, 2, false },
        { "One effect.", &last, 1, true },
    };

    puts("mode\tcase\tchoice\tcalls\tprompt\tfirst\tsecond\tcount\trandom");
    for (size_t mode = 0; mode < N_ELEMENTS(choices); ++mode) {
        get_effect_from_list_hook = mode ? choose : NULL;
        response = choices[mode];
        for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
            calls = 0;
            seen_prompt = "<uncalled>";
            seen_first = -1;
            seen_second = -1;
            seen_count = -999;
            seen_random = false;
            int choice = get_effect_from_list(cases[i].prompt, cases[i].effect,
                cases[i].count, cases[i].allow_random);
            printf("%zu\t%zu\t%d\t%d\t%s\t%d\t%d\t%d\t%d\n", mode, i, choice, calls,
                seen_prompt, seen_first, seen_second, seen_count, seen_random);
        }
    }
    get_effect_from_list_hook = NULL;
    return 0;
}
