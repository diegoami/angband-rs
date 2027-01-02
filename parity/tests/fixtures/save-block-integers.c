#include "angband.h"
#include "savefile.h"
#include "z-util.h"
#include <inttypes.h>
#include <setjmp.h>

enum accessor { U16, S16, U32, S32 };

static jmp_buf failed_read;
static uint16_t u16;
static int16_t s16;
static uint32_t u32;
static int32_t s32;

static void observe_quit(const char *message)
{
    if (!message || strcmp(message, "Broken savefile - probably from a development version")) {
        exit(2);
    }
    longjmp(failed_read, 1);
}

static void read_value(enum accessor kind)
{
    switch (kind) {
        case U16: rd_u16b(&u16); break;
        case S16: rd_s16b(&s16); break;
        case U32: rd_u32b(&u32); break;
        case S32: rd_s32b(&s32); break;
    }
}

static int64_t value_after_read(enum accessor kind)
{
    switch (kind) {
        case U16: return u16;
        case S16: return s16;
        case U32: return u32;
        case S32: return s32;
    }
    abort();
}

static void run(enum accessor kind, const char *name, uint8_t *input,
    uint32_t length, uint32_t start, uint32_t initial_check)
{
    const char *names[] = { "u16", "s16", "u32", "s32" };

    buffer = input;
    buffer_size = length;
    buffer_pos = start;
    buffer_check = initial_check;
    u16 = UINT16_C(0xa5a5);
    s16 = (int16_t)u16;
    u32 = UINT32_C(0xa5a5a5a5);
    s32 = (int32_t)u32;

    const char *status;
    if (setjmp(failed_read)) {
        status = "broken";
    } else {
        read_value(kind);
        status = "ok";
    }

    printf("%s\t%s\t", names[kind], name);
    if (!length) putchar('-');
    for (uint32_t i = 0; i < length; ++i) printf("%02x", (unsigned)input[i]);
    printf("\t%" PRIu32 "\t%" PRIu32 "\t%s\t%" PRIi64 "\t%" PRIu32 "\t%" PRIu32 "\n",
        start, initial_check, status, value_after_read(kind), buffer_pos, buffer_check);
}

int main(void)
{
    uint8_t zero[] = {0, 0, 0, 0};
    uint8_t max_positive[] = {0xff, 0xff, 0xff, 0x7f};
    uint8_t min_signed[] = {0, 0, 0, 0x80};
    uint8_t ones[] = {0xff, 0xff, 0xff, 0xff};
    uint8_t mixed[] = {0x99, 0xfe, 0x9a, 0x76, 0xdc, 0x17};

    quit_aux = observe_quit;
    puts("kind\tcase\tinput\tstart\tinitial_check\tstatus\toutput\tposition\tchecksum");
    for (enum accessor kind = U16; kind <= S32; ++kind) {
        uint32_t width = kind < U32 ? 2 : 4;
        run(kind, "zero", zero, width, 0, 17);
        run(kind, "max-positive", max_positive + 4 - width, width, 0, 0);
        run(kind, "min-signed", min_signed + 4 - width, width, 0, 0);
        run(kind, "ones", ones, width, 0, 0);
        run(kind, "offset-wrap", mixed, width + 2, 1, UINT32_MAX - 2);
        run(kind, "exhausted", mixed, width, width, 88);
        for (uint32_t prefix = 0; prefix < width; ++prefix) {
            run(kind, "truncated", mixed + 1, prefix, 0, UINT32_MAX - 2);
        }
    }
    quit_aux = NULL;
    return 0;
}
