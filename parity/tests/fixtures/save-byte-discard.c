#include "angband.h"
#include "savefile.h"
#include "z-util.h"
#include <inttypes.h>
#include <setjmp.h>

/* PINNED_DISCARD_READER */

static jmp_buf failed_read;

static void observe_quit(const char *message)
{
    if (!message || strcmp(message, "Broken savefile - probably from a development version")) exit(2);
    longjmp(failed_read, 1);
}

static void record(const char *scenario, uint8_t *input, uint32_t length,
    uint32_t start, uint32_t checksum, int count)
{
    buffer = input;
    buffer_size = length;
    buffer_pos = start;
    buffer_check = checksum;
    const char *status;
    if (setjmp(failed_read)) {
        status = "broken";
    } else {
        strip_bytes(count);
        status = "ok";
    }
    printf("%s\t", scenario);
    if (!length) putchar('-');
    for (uint32_t i = 0; i < length; ++i) printf("%02x", (unsigned)input[i]);
    printf("\t%" PRIu32 "\t%" PRIu32 "\t%d\t%s\t%" PRIu32 "\t%" PRIu32 "\n",
        start, checksum, count, status, buffer_pos, buffer_check);
}

int main(void)
{
    uint8_t data[] = {0x11, 0xff, 0x00, 0x94, 0x06};
    quit_aux = observe_quit;
    puts("scenario\tpayload\tstart\tinitial_checksum\tcount\tstatus\tposition\tchecksum");
    record("zero", data, sizeof(data), 0, 0, 0);
    record("zero-exhausted", NULL, 0, 0, 11, 0);
    record("single", data, sizeof(data), 0, 0, 1);
    record("sidebar-absent", data, sizeof(data), 1, 100, 1);
    record("complete", data, sizeof(data), 0, 0, sizeof(data));
    record("short", data, sizeof(data), 0, UINT32_MAX-100, 6);
    record("offset-wrap", data, sizeof(data), 1, UINT32_MAX-100, 3);
    record("at-end", data, sizeof(data), sizeof(data), 83, 1);
    record("past-end", data, sizeof(data), sizeof(data)+1, 83, 1);
    record("negative-count", data, sizeof(data), 2, 0, -1);
    quit_aux = NULL;
    return 0;
}
