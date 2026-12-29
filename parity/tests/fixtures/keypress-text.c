#include "angband.h"
#include "ui-event.h"
#include <inttypes.h>

static void capture(const char *text, size_t capacity)
{
    struct keypress keys[12];
    memset(keys, 0, sizeof(keys));
    for (size_t i = 0; i < N_ELEMENTS(keys); ++i) {
        keys[i].type = EVT_MOUSE;
        keys[i].code = 123;
        keys[i].mods = 63;
    }
    keypress_from_text(keys, capacity, text);
    printf("%zu\t", capacity);
    for (size_t i = 0; text[i]; ++i) printf("%02x", (unsigned char)text[i]);
    if (!text[0]) putchar('-');
    printf("\t%" PRIu32 "\t", keycode_find_code(text, strlen(text)));
    for (size_t i = 0; i < N_ELEMENTS(keys); ++i) {
        printf("%s%d:%" PRIu32 ":%u", i ? "," : "", keys[i].type,
            keys[i].code, keys[i].mods);
    }
    putchar('\n');
}

int main(void)
{
    static const char *names[] = {
        "", "E", "Es", "Esc", "Escape", "EscapeX", "Enter", "Tab", "Delete",
        "Backspace", "Down", "Left", "Right", "Up", "F1", "F2", "F3",
        "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13",
        "F14", "F15", "F", "Help", "Home", "PageUp", "End", "PageDown", "Insert",
        "Pause", "Break", "Begin", "B", "Unknown", "escape",
    };
    static const char *keys[] = {
        "", "abc", "abcdefghijklmnop", "^@^A^Z^_^a^z^`^{",
        "^1^ [Enter]^[Down]x", "{^SAMK}a{S}x{K}9", "{}b{A}{M}x", "{X}x",
        "a{S", "a[Esc", "a[bad]x", "[Down][F10]z", "[F1][F15]", "[]z",
        "\\a\\\\\\^\\[\\{\\z", "\\x00\\x7f\\xFFx", "\\xAZ", "a\\", "a^",
        "\\x", "\\xF", "a\x80" "b", "\\\x80", "{^}",
    };
    puts("capacity\tbytes_hex\tfull_lookup\tkeys");
    for (size_t i = 0; i < N_ELEMENTS(names); ++i) {
        char bracketed[32];
        capture(names[i], 12);
        strnfmt(bracketed, sizeof(bracketed), "[%s]", names[i]);
        capture(bracketed, 12);
    }
    for (size_t i = 0; i < N_ELEMENTS(keys); ++i) {
        for (size_t n = 1; n <= 12; n += (n < 4 ? 1 : 8)) capture(keys[i], n);
    }
    return 0;
}
