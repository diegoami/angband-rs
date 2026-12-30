#include "angband.h"
#include "cave.h"
#include "game-input.h"
#include "message.h"
#include "player.h"
#include "player-util.h"

static const int *responses;
static size_t remaining;

static int choose(const char *prompt, int maximum)
{
    int answer = 0;
    if (remaining > 0) {
        answer = *responses++;
        --remaining;
    }
    answer = MIN(answer, maximum);
    printf("Q\t%d\t%s\t%d\n", maximum, prompt, answer);
    return answer;
}

static void run(int scenario, int maximum, bool force, const int *input, size_t count)
{
    struct player p = { .max_depth = maximum, .recall_depth = 8 };
    struct chunk levels[] = { { .depth = 2 }, { .depth = 5 }, { .depth = 14 }, { .depth = 2 } };
    struct chunk *saved[] = { &levels[0], &levels[1], &levels[2], &levels[3] };
    bool accepted;

    chunk_list = saved;
    chunk_list_max = N_ELEMENTS(saved);
    responses = input;
    remaining = count;
    get_quantity_hook = choose;
    p.opts.opt[OPT_birth_force_descend] = force;
    messages_init();
    printf("C\t%d\n", scenario);
    accepted = player_get_recall_depth(&p);
    printf("R\t%d\t%d\t%d\t%s\tend\n", accepted, p.recall_depth,
        message_count(0), message_str(0));
    messages_free();
    get_quantity_hook = NULL;
    chunk_list = NULL;
    chunk_list_max = 0;
}

int main(void)
{
    const int cancel[] = { 0 };
    const int visited[] = { 5 };
    const int retry[] = { 8, 3, 0 };
    const int retry_visited[] = { 8, 2 };
    const int above_max[] = { 999 };
    run(0, 0, false, visited, N_ELEMENTS(visited));
    run(1, 14, true, visited, N_ELEMENTS(visited));
    run(2, 14, false, cancel, N_ELEMENTS(cancel));
    run(3, 14, false, visited, N_ELEMENTS(visited));
    run(4, 14, false, retry, N_ELEMENTS(retry));
    run(5, 14, false, retry_visited, N_ELEMENTS(retry_visited));
    run(6, 14, false, above_max, N_ELEMENTS(above_max));
    run(7, -1, false, visited, N_ELEMENTS(visited));
    return 0;
}
