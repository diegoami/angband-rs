#include "angband.h"
#include "game-event.h"
#include "savefile.h"
#include "z-file.h"

static void header_case(const char *user, bool block, uint8_t *input, size_t length)
{
    char path[1024];
    path_build(path, sizeof(path), user, "save-header");
    ang_file *file = file_open(path, MODE_WRITE, FTYPE_RAW);
    if (!file || (length && !file_write(file, (const char *)input, length)))
        exit(2);
    file_close(file);
    file = file_open(path, MODE_READ, FTYPE_RAW);
    if (!file) exit(3);

    struct blockheader header = {0};
    int status = block ? next_blockheader(file, &header) : check_header(file);
    unsigned char next = 0;
    int count = file_read(file, (char *)&next, 1);
    file_close(file);

    printf("%s\t", block ? "block" : "magic");
    if (!length) putchar('-');
    for (size_t i = 0; i < length; ++i) printf("%02x", (unsigned)input[i]);
    printf("\t%d\t%s\t%u\t%u\t%d\n", status,
        header.name[0] ? header.name : "-", header.version, header.size,
        count == 1 ? (int)next : -1);
}

static void observe_note(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event != EVENT_INITSTATUS || !data) exit(4);
    printf("note\t%s\t%d\n", data->message.msg ? data->message.msg : "-",
        data->message.type);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    puts("kind\tinput\tstatus\tname\tversion\tsize\tnext_byte");
    uint8_t magic[] = "SaveVNLA!";
    for (size_t length = 0; length < sizeof(magic); ++length)
        header_case(argv[1], false, magic, length);
    for (size_t i = 0; i < 8; ++i) {
        magic[i] ^= 0x80;
        header_case(argv[1], false, magic, 9);
        magic[i] ^= 0x80;
    }

    uint8_t header[29] = {
        'p', 'l', 'a', 'y', 'e', 'r', 0, 'x', 0, 0, 0, 0, 0, 0, 0, 0,
        0xef, 0xcd, 0xab, 0x89, 3, 0, 0, 0, 0xd1, 0x34, 0x12, 0xfe, 0x23
    };
    for (size_t length = 0; length <= sizeof(header); ++length)
        header_case(argv[1], true, header, length);
    const uint32_t sizes[] = {0, 1, 2, 3, 4, 5, 28, 255, 257, 0xfffffffc, 0xffffffff};
    for (size_t i = 0; i < N_ELEMENTS(sizes); ++i) {
        for (size_t j = 0; j < 4; ++j) header[20 + j] = sizes[i] >> (8 * j);
        header_case(argv[1], true, header, sizeof(header));
    }
    header[15] = '!';
    header_case(argv[1], true, header, sizeof(header));
    memcpy(header, "abcdefghijklmno", 16);
    header_case(argv[1], true, header, sizeof(header));
    header[0] = 0;
    header_case(argv[1], true, header, sizeof(header));

    event_add_handler(EVENT_INITSTATUS, observe_note, NULL);
    note("Loading a save file");
    note("");
    note(NULL);
    event_remove_handler(EVENT_INITSTATUS, observe_note, NULL);
    return 0;
}
