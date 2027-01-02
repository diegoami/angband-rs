#include "angband.h"
#include "savefile.h"
#include "z-util.h"
#include <inttypes.h>
#include <setjmp.h>

static jmp_buf failed_read;
static uint8_t output[6];

static void observe_quit(const char *message)
{
    if (!message || strcmp(message, "Broken savefile - probably from a development version")) exit(2);
    longjmp(failed_read, 1);
}

static void emit_hex(const uint8_t *bytes, uint32_t length)
{
    if (!length) putchar('-');
    for (uint32_t i = 0; i < length; ++i) printf("%02x", (unsigned)bytes[i]);
}

static void run(const char *name, const char *input, uint32_t length, int max,
    uint32_t start, uint32_t initial_check)
{
    buffer = (uint8_t *)input;
    buffer_size = length;
    buffer_pos = start;
    buffer_check = initial_check;
    memset(output, 0xaa, sizeof(output));

    const char *status;
    if (setjmp(failed_read)) {
        status = "broken";
    } else {
        if (max == 0) rd_byte(output);
        else rd_string((char *)output, max);
        status = "ok";
    }

    printf("%s\t", name);
    emit_hex((const uint8_t *)input, length);
    printf("\t%d\t%" PRIu32 "\t%" PRIu32 "\t%s\t", max, start, initial_check, status);
    emit_hex(output, sizeof(output));
    printf("\t%" PRIu32 "\t%" PRIu32 "\n", buffer_pos, buffer_check);
}

int main(void)
{
    quit_aux = observe_quit;
    puts("case\tinput\tmax\tstart\tinitial_check\tstatus\toutput\tposition\tchecksum");
    run("byte-empty", "", 0, 0, 0, 0);
    run("byte-zero", "\0X", 2, 0, 0, 17);
    run("byte-high-wrap", "X\xffY", 3, 0, 1, UINT32_MAX - 2);
    run("byte-exhausted", "X", 1, 0, 1, 88);
    run("empty-string", "\0Z", 2, 6, 0, 0);
    run("one-byte-capacity", "cat\0Z", 5, 1, 0, 0);
    run("fits", "cat\0Z", 5, 4, 0, 0);
    run("clipped-binary", "X\xff\x80" "a\0Z", 6, 3, 1, 5);
    run("no-terminator", "ABCD", 4, 3, 0, 0);
    quit_aux = NULL;
    return 0;
}
