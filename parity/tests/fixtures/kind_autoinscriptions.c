/* Compare kind autoinscription registration against the pinned C functions. */
#include "init.h"
#include "obj-ignore.h"
#include "z-quark.h"

static void report_value(const char *test, int value)
{
    printf("kind-inscription %s %d\n", test, value);
}

static void report_note(const char *test, struct object_kind *kind, bool aware)
{
    const char *note = get_autoinscription(kind, aware);
    printf("kind-inscription %s [%s]\n", test, note ? note : "<missing>");
}

int main(void)
{
    static struct object_kind kinds[2];
    static struct angband_constants constants = { .k_max = 2 };
    k_info = kinds;
    z_info = &constants;
    quarks_init();

    report_note("missing-kind", NULL, true);
    report_value("add-negative-kind", add_autoinscription(-1, "invalid", true));
    report_value("add-past-kind-table", add_autoinscription(2, "invalid", false));
    report_value("remove-missing-kind", remove_autoinscription(-1));
    report_value("remove-empty-slot", remove_autoinscription(0));
    report_value("add-unaware-note", add_autoinscription(0, "unaware", false));
    report_value("add-aware-note-before-awareness", add_autoinscription(0, "aware", true));
    report_note("read-unaware-note", &kinds[0], false);
    report_note("read-aware-note-before-awareness", &kinds[0], true);
    report_value("share-note-with-second-kind", add_autoinscription(1, "unaware", false));
    report_value("first-note-uses-first-quark", kinds[0].note_unaware == 1);
    report_value("shared-note-uses-same-quark", kinds[0].note_unaware == kinds[1].note_unaware);

    report_value("null-add-selects-current-awareness", add_autoinscription(0, NULL, true));
    report_note("cleared-unaware-note", &kinds[0], false);
    report_note("aware-note-survives-unaware-removal", &kinds[0], true);
    report_note("other-kind-keeps-shared-note", &kinds[1], false);

    kinds[0].aware = true;
    report_value("add-empty-unaware-note-after-awareness", add_autoinscription(0, "", false));
    report_value("remove-aware-note", remove_autoinscription(0));
    report_value("repeat-aware-removal", remove_autoinscription(0));
    report_note("cleared-aware-note", &kinds[0], true);
    report_note("empty-unaware-note-survives-aware-removal", &kinds[0], false);

    quarks_free();
    return 0;
}
