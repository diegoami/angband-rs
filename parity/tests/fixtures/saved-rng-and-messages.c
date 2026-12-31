#include "angband.h"
#include "message.h"
#include "savefile.h"
#include "z-rand.h"
#include "z-util.h"
#include <inttypes.h>
#include <setjmp.h>

static jmp_buf failed_read;

static void observe_quit(const char *message)
{
    if (!message || strcmp(message, "Broken savefile - probably from a development version")) {
        exit(2);
    }
    longjmp(failed_read, 1);
}

static void put_u16(uint8_t *output, uint16_t value)
{
    output[0] = (uint8_t)value;
    output[1] = (uint8_t)(value >> 8);
}

static void put_u32(uint8_t *output, uint32_t value)
{
    put_u16(output, (uint16_t)value);
    put_u16(output + 2, (uint16_t)(value >> 16));
}

static uint8_t *put_message(uint8_t *output, const char *text, uint16_t type)
{
    size_t length = strlen(text) + 1;

    memcpy(output, text, length);
    put_u16(output + length, type);
    return output + length + 2;
}

static void print_hex(const uint8_t *input, size_t length)
{
    for (size_t j = 0; j < length; ++j) printf("%02x", (unsigned)input[j]);
}

static void run(const char *kind, const char *name, uint8_t *input, uint32_t length,
    int (*load)(void), void (*report)(bool))
{
    buffer = input;
    buffer_size = length;
    buffer_pos = 0;
    buffer_check = UINT32_MAX - 100;

    bool ok;
    if (setjmp(failed_read)) {
        ok = false;
    } else {
        if (load() != 0) exit(3);
        ok = true;
    }

    printf("%s\t%s\t", kind, name);
    print_hex(input, length);
    printf("\t%s\t%" PRIu32 "\t%" PRIu32 "\t", ok ? "ok" : "broken", buffer_pos, buffer_check);
    report(ok);
    putchar('\n');
}

static void report_rng(bool ok)
{
    printf("%d,%08" PRIx32 ",%" PRIu32, Rand_quick, Rand_value, state_i);
    for (int j = 0; j < RAND_DEG; ++j) printf(",%08" PRIx32, STATE[j]);
    if (ok) {
        int32_t first = randint0(100003);
        int32_t second = randint0(97);
        printf("/%" PRId32 ",%" PRId32, first, second);
    }
}

static void run_rng(const char *name, uint8_t *input, uint32_t length, uint32_t index)
{
    Rand_quick = true;
    Rand_value = UINT32_C(0xdeadbeef);
    state_i = 17;
    for (uint32_t j = 0; j < RAND_DEG; ++j) STATE[j] = UINT32_C(0xa5a50000) + j;
    put_u32(input + 4, index);
    run("rng", name, input, length, rd_randomizer, report_rng);
}

static void report_messages(bool ok)
{
    (void)ok;
    for (uint16_t age = 0; age < messages_num(); ++age) {
        const char *text = message_str(age);
        if (age) putchar(',');
        printf("%u:%u:", (unsigned)message_type(age), (unsigned)message_count(age));
        print_hex((const uint8_t *)text, strlen(text));
    }
}

static void run_messages(const char *name, uint8_t *input, uint8_t *end)
{
    messages_init();
    message_add("existing", 2);
    run("messages", name, input, (uint32_t)(end - input), rd_messages, report_messages);
    messages_free();
}

int main(void)
{
    uint8_t rng_block[4 * 64 + 2];
    for (uint32_t j = 0; j < 64; ++j) {
        put_u32(rng_block + 4 * j, UINT32_C(0x10203040) ^ ((j + 1) * UINT32_C(0x9e3779b9)));
    }
    put_u16(rng_block + 4 * 64, UINT16_C(0xcdef));

    quit_aux = observe_quit;
    puts("block\tcase\tinput\tresult\tposition\tchecksum\tstate");
    run_rng("complete-overflow-index", rng_block, sizeof(rng_block), UINT32_MAX);
    run_rng("complete-zero-index", rng_block, 256, 0);
    run_rng("empty", rng_block, 0, UINT32_MAX);
    run_rng("partial-value", rng_block, 3, UINT32_MAX);
    run_rng("before-index", rng_block, 4, UINT32_MAX);
    run_rng("partial-index", rng_block, 7, UINT32_MAX);
    run_rng("first-padding", rng_block, 11, UINT32_MAX);
    run_rng("partial-state", rng_block, 34, UINT32_MAX);
    run_rng("last-padding", rng_block, 255, UINT32_MAX);

    uint8_t message_block[320];
    uint8_t *entry = put_message(message_block + 2, "unread", 9);
    put_u16(message_block, 0);
    run_messages("zero-count", message_block, entry);
    put_u16(message_block, (uint16_t)-2);
    run_messages("negative-count", message_block, entry);
    put_u16(message_block, (uint16_t)INT16_MIN);
    run_messages("minimum-count", message_block, entry);

    put_u16(message_block, 6);
    entry = put_message(message_block + 2, "existing", 2);
    entry = put_message(entry, "oldest saved text", 4);
    entry = put_message(entry, "again", 18);
    entry = put_message(entry, "again", 18);
    entry = put_message(entry, "again", 65535);
    entry = put_message(entry, "newest", 0);
    run_messages("order-repeats-types", message_block, entry);

    const char binary[] = {(char)0xff, (char)0x80, 'z', '\0'};
    put_u16(message_block, 2);
    entry = put_message(message_block + 2, "", 1);
    entry = put_message(entry, binary, 60000);
    run_messages("empty-and-binary", message_block, entry);

    char exact[128];
    char long_text[143];
    memset(exact, 'e', sizeof(exact) - 1);
    exact[sizeof(exact) - 1] = '\0';
    memset(long_text, 'l', sizeof(long_text) - 1);
    long_text[sizeof(long_text) - 1] = '\0';
    put_u16(message_block, 3);
    entry = put_message(message_block + 2, exact, 5);
    entry = put_message(entry, long_text, 256);
    entry = put_message(entry, "after the long record", 7);
    run_messages("bounded-text", message_block, entry);

    run_messages("short-count", message_block, message_block + 1);
    put_u16(message_block, 1);
    memcpy(message_block + 2, "unterminated", 12);
    run_messages("short-text", message_block, message_block + 14);

    put_u16(message_block, 2);
    entry = put_message(message_block + 2, "retained", 10);
    uint8_t *end = put_message(entry, "incomplete type", 23456);
    run_messages("short-type-after-entry", message_block, end - 1);
    memcpy(entry, long_text, sizeof(long_text) - 1);
    run_messages("short-long-text-after-entry", message_block, entry + sizeof(long_text) - 1);

    quit_aux = NULL;
    return 0;
}
