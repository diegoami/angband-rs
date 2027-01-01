#include "angband.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "object.h"
#include "obj-knowledge.h"
#include "player-birth.h"
#include "player.h"
#include "z-file.h"

static char seen[256];
static size_t seen_count;

static void observe(game_event_type event, game_event_data *data, void *user)
{
    char mark = 'M';
    if (event == EVENT_INVENTORY) mark = 'I';
    else if (event == EVENT_EQUIPMENT) mark = 'E';
    assert(seen_count + 1 < sizeof(seen));
    seen[seen_count++] = mark;
    seen[seen_count] = '\0';
}

static void begin_case(int known_flag)
{
    of_wipe(player->obj_k->flags);
    if (known_flag > 0) of_on(player->obj_k->flags, known_flag);
    messages_free();
    messages_init();
    seen_count = 0;
    seen[0] = '\0';
    state_i = 0;
    Rand_state_init(103);
    Rand_quick = false;
}

static void report(const char *scenario, int input, const char *shape, int known_flag)
{
    size_t i;
    printf("%s\t%d\t%s\t%d\t%s\t%d\t", scenario, input, shape, known_flag,
        seen, randint0(1000000));
    for (i = 0; i < OF_SIZE; ++i) printf("%02x", (unsigned)player->obj_k->flags[i]);
    for (int age = (int)messages_num() - 1; age >= 0; --age) {
        printf("\t%u:%s", message_type((uint16_t)age), message_str((uint16_t)age));
    }
    putchar('\n');
}

static void direct(const char *scenario, int flag, int known_flag)
{
    begin_case(known_flag);
    player_learn_flag(player, flag);
    report(scenario, flag, "-", known_flag);
}

static void shape_case(const char *name, int known_flag)
{
    begin_case(known_flag);
    shape_learn_on_assume(player, name);
    report("shape", 0, name, known_flag);
}

int main(int argc, char **argv)
{
    struct player_shape mixed = { .name = "Mixed control" };
    struct player_shape *stock;
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;
    init_angband();
    state_i = 0;
    Rand_state_init(85);
    Rand_quick = false;
    if (!player_make_simple("Human", "Warrior", "Rune")) return 3;
    event_add_handler(EVENT_MESSAGE, observe, NULL);
    event_add_handler(EVENT_INVENTORY, observe, NULL);
    event_add_handler(EVENT_EQUIPMENT, observe, NULL);
    stock = shapes;
    mixed.next = stock;
    of_on(mixed.flags, OF_TELEPATHY);
    of_on(mixed.flags, OF_SEE_INVIS);
    of_on(mixed.flags, OF_REGEN);
    of_on(mixed.flags, OF_FREE_ACT);
    shapes = &mixed;

    puts("scenario\tinput\tshape\tknown_input\tevents\tnext_rng\tflags_hex\tmessages_oldest_first");
    direct("direct-new", OF_REGEN, 0);
    direct("direct-new", OF_FREE_ACT, 0);
    direct("direct-new", OF_SEE_INVIS, 0);
    direct("direct-known", OF_SEE_INVIS, OF_SEE_INVIS);
    direct("direct-known", OF_REGEN, OF_REGEN);
    shape_case("normal", 0);
    shape_case("fox", 0);
    shape_case("Pukel-man", 0);
    shape_case("eagle", 0);
    shape_case("eagle", OF_SEE_INVIS);
    shape_case("vampire", 0);
    shape_case("Mixed control", 0);
    shape_case("Mixed control", OF_TELEPATHY);
    shape_case("Mixed control", OF_SEE_INVIS);

    shapes = stock;
    event_remove_handler(EVENT_MESSAGE, observe, NULL);
    event_remove_handler(EVENT_INVENTORY, observe, NULL);
    event_remove_handler(EVENT_EQUIPMENT, observe, NULL);
    cleanup_angband();
    return 0;
}
