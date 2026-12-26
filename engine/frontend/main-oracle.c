/*
 * main-oracle.c -- deterministic, no-display scripted Angband frontend.
 *
 * Adapted from borg-reborn-rs 5adfae90569b0194e9d7deb7383441fabf2bef6a
 * (main-borgh.c) and upstream main-test.c at the engine pin.  It contains no
 * Borg activation or decision code.  Recorded keys are data, not a policy.
 */
#include "angband.h"
#include "buildid.h"
#include "cave.h"
#include "game-event.h"
#include "game-input.h"
#include "game-world.h"
#include "generate.h"
#include "grafmode.h"
#include "init.h"
#include "main.h"
#include "main-borgh.h"
#include "main-oracle.h"
#include "mon-make.h"
#include "mon-util.h"
#include "monster.h"
#include "obj-chest.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "obj-util.h"
#include "object.h"
#include "option.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "player-history.h"
#include "player-timed.h"
#include "player-util.h"
#include "player.h"
#include "synthetic-build.h"
#include "trap.h"
#include "dump_data.h"
#include "ui-game.h"
#include "ui-input.h"
#include "ui-menu.h"
#include "ui-prefs.h"
#include "ui-term.h"
#include "vec_cave.h"
#include "vec_character.h"
#include "vec_data.h"
#include "vec_obj.h"
#include "vec_z.h"

#include <errno.h>
#include <limits.h>
#include <stdarg.h>
#include <unistd.h>

#if defined(USE_ORACLE) && defined(BORG_HARNESS)

extern struct keypress (*inkey_hack)(int flush_first);
extern struct chest_trap *chest_traps;

#define ORACLE_SCRIPT_MAX 100000
#define ORACLE_REPLAY_MAX 1000000
#define ORACLE_AUTO_MAX 64
#define ORACLE_AUTO_START 0x7fffffff
#define ORACLE_AUTO_RACE 0x7ffffffe
#define ORACLE_AUTO_CLASS 0x7ffffffd
#define ORACLE_MAX_OPTIONS OPT_MAX
/* player.h exposes this upstream value only under ALLOW_BORG.  Replaying a
 * recorded Borg game carries the same no-score bit without compiling a Borg. */
#define ORACLE_NOSCORE_BORG 0x0020

struct script_line {
	char *text;
	int line;
};

struct replay_entry {
	long turn;
	struct keypress key;
	int line;
};

static struct script_line *script_lines;
static int script_count, script_pos;
static struct replay_entry *replay_entries;
static int replay_count, replay_pos;
static struct keypress auto_script[ORACLE_AUTO_MAX];
static int auto_len, auto_pos;
static struct keypress pending_key;
static bool pending_key_valid;

static const char *opt_output;
static const char *opt_case;
static const char *opt_script;
static const char *opt_keys;
static const char *init_capture_command;
static const char *opt_race_name;
static const char *opt_class_name;
static const char *opt_start_build;
static const char *opt_start_monsters;
/* No default: a path relative to the working directory would make a case depend on
 * where the driver was started. */
static const char *opt_world_root;
static const char *opt_world_name;
static int opt_race, opt_class;
static long opt_turns;
static int opt_stop_level, opt_stop_depth, opt_start_depth;
static bool opt_exact_turns;
static bool opt_borg_init_draw = true;
static bool seed_seen;
static char *case_directory;
static char *option_names[ORACLE_MAX_OPTIONS];
static int option_values[ORACLE_MAX_OPTIONS];
static int option_count;

static FILE *keylog_fp, *msglog_fp, *statelog_fp, *commands_fp;
static unsigned long keys_logged;
static int accepted_commands;
static bool options_pending = true;
static bool replay_active;
static bool in_replay_setup;
static bool finished;
static bool synthetic_start_authorized;
static int initial_depth, initial_cave_depth, initial_clevel;
static int initial_max_hp, initial_max_sp;
static bool initial_generation_pending;
static int start_monsters_requested, start_monsters_placed;
static char start_build_sha256[65];
static char failure_text[1024];
static int level_dump_sequence, player_dump_sequence;
static bool dump_store_requested, dump_store_done;
static bool dump_init_requested, dump_init_done;
static bool case_has_command_section;
static bool verbose;

static void oracle_finish(const char *reason, int status);

static void oracle_fail(const char *fmt, ...)
{
	va_list ap;
	if (!failure_text[0]) {
		va_start(ap, fmt);
		vsnprintf(failure_text, sizeof(failure_text), fmt, ap);
		va_end(ap);
	}
	fprintf(stderr, "oracle: %s\n", failure_text);
	oracle_finish("error", 2);
	_exit(2);
}

static void *grow_array(void *ptr, size_t *capacity, size_t size, int count)
{
	if ((size_t)count < *capacity) return ptr;
	*capacity = *capacity ? *capacity * 2 : 128;
	if (*capacity > (SIZE_MAX / size)) oracle_fail("input is too large");
	return mem_realloc(ptr, *capacity * size);
}

static long parse_long(const char *text, long min, long max, const char *what)
{
	char *end;
	long value;
	if (!text || !*text) oracle_fail("missing %s", what);
	errno = 0;
	value = strtol(text, &end, 10);
	if (errno == ERANGE || end == text || *end || value < min || value > max)
		oracle_fail("malformed %s '%s' (expected %ld..%ld)", what, text, min, max);
	return value;
}

static unsigned long parse_hex(const char *text, unsigned long max,
	const char *what)
{
	char *end;
	unsigned long value;
	if (!text || !*text || *text == '-') oracle_fail("malformed %s", what);
	errno = 0;
	value = strtoul(text, &end, 16);
	if (errno == ERANGE || end == text || *end || value > max)
		oracle_fail("malformed %s '%s'", what, text);
	return value;
}

static uint32_t parse_seed(const char *text)
{
	char *end;
	unsigned long long value;
	if (!text || !*text || *text == '-') oracle_fail("malformed seed '%s'", text ? text : "");
	errno = 0;
	value = strtoull(text, &end, 0);
	if (errno == ERANGE || end == text || *end || value > UINT32_MAX)
		oracle_fail("seed must be an unsigned 32-bit integer: '%s'", text);
	borgh_seed = (uint32_t)value;
	borgh_seed_set = true;
	seed_seen = true;
	return (uint32_t)value;
}

static int parse_bool(const char *text)
{
	if (streq(text, "true") || streq(text, "1")) return 1;
	if (streq(text, "false") || streq(text, "0")) return 0;
	oracle_fail("boolean must be true, false, 1 or 0: '%s'", text);
	return 0;
}

static void json_str(FILE *fp, const char *s)
{
	fputc('"', fp);
	for (; s && *s; s++) {
		unsigned char c = (unsigned char)*s;
		if (c == '"' || c == '\\') fprintf(fp, "\\%c", c);
		else if (c < 0x20) fprintf(fp, "\\u%04x", c);
		else fputc(c, fp);
	}
	fputc('"', fp);
}

static char *path_relative_to_case(const char *path)
{
	if (!path || !*path) oracle_fail("empty path");
	if (path[0] == '/' || !case_directory) return string_make(path);
	return string_make(format("%s/%s", case_directory, path));
}

static void set_path(const char **slot, const char *path, bool case_relative)
{
	char *copy = case_relative ? path_relative_to_case(path) : string_make(path);
	*slot = copy;
}

static int tokenize(char *text, char **argv, int max)
{
	int argc = 0;
	char *p = text;
	while (*p) {
		char *out;
		char quote = 0;
		while (*p == ' ' || *p == '\t') p++;
		if (!*p) break;
		if (argc == max) oracle_fail("too many arguments in command line");
		argv[argc++] = p;
		out = p;
		while (*p && (quote || (*p != ' ' && *p != '\t'))) {
			if (quote) {
				if (*p == quote) {
					quote = 0;
					p++;
					continue;
				}
			} else if (*p == '"' || *p == '\'') {
				quote = *p++;
				continue;
			}
			if (*p == '\\' && p[1]) p++;
			*out++ = *p++;
		}
		if (quote) oracle_fail("unterminated quote in command line");
		if (*p) *p++ = '\0';
		*out = '\0';
	}
	return argc;
}

static void require_args(int argc, int n, const char *command)
{
	if (argc != n) oracle_fail("%s expects %d argument%s, got %d", command,
		n - 1, n - 1 == 1 ? "" : "s", argc - 1);
}

static void add_option(const char *name, int value)
{
	int i;
	if (!name || !*name) oracle_fail("empty option name");
	for (i = 0; i < option_count; i++)
		if (streq(option_names[i], name))
			oracle_fail("duplicate option '%s'", name);
	if (option_count == ORACLE_MAX_OPTIONS) oracle_fail("too many options");
	option_names[option_count] = string_make(name);
	option_values[option_count++] = value;
}

static void option_argument(const char *spec)
{
	char *copy = string_make(spec);
	char *eq = strchr(copy, '=');
	if (!eq || eq == copy || !eq[1]) oracle_fail("option must be NAME=BOOL");
	*eq++ = '\0';
	add_option(copy, parse_bool(eq));
	string_free(copy);
}

static void apply_options(bool before_birth)
{
	int i;
	if (!player) oracle_fail("options requested before player initialization");
	for (i = 0; i < option_count; i++) {
		/* main-borgh's synthetic transition sets these only after ordinary
		 * birth and the initial town.  Applying them earlier changes that town's
		 * RNG stream, so defer exactly those two until prepare_replay(). */
		if (before_birth && opt_start_depth &&
			(streq(option_names[i], "birth_force_descend") ||
			 streq(option_names[i], "birth_no_recall")))
			continue;
		if (!option_set(option_names[i], option_values[i]))
			oracle_fail("unknown option name '%s'", option_names[i]);
		/* option_set() can enable the paired score option.  Input order is the C
		 * policy for an explicitly named score option. */
	}
	options_pending = false;
}

static void isolate_output_path(char **directory, const char *name)
{
	char path[1024];
	if (path_build(path, sizeof(path), opt_output, name) >= sizeof(path))
		oracle_fail("output path is too long");
	string_free(*directory);
	*directory = string_make(path);
	if (!dir_exists(path) && !dir_create(path))
		oracle_fail("cannot create output directory %s", path);
}

static FILE *output_file(const char *name, bool exclusive)
{
	char path[1024];
	FILE *fp;
	path_build(path, sizeof(path), opt_output, name);
	fp = fopen(path, exclusive ? "wbx" : "wb");
	if (!fp) oracle_fail("cannot create %s", path);
	return fp;
}

static FILE *numbered_dump(const char *stem, int *sequence)
{
	char name[128];
	strnfmt(name, sizeof(name), "%s-%03d.jsonl", stem, ++*sequence);
	return output_file(name, true);
}

static void close_log(FILE **fp, bool *io_error)
{
	if (!*fp) return;
	if (ferror(*fp) || fclose(*fp)) *io_error = true;
	*fp = NULL;
}

static void write_summary(const char *reason, int status)
{
	FILE *fp;
	int i;
	bool io_error = false;
	close_log(&keylog_fp, &io_error);
	close_log(&msglog_fp, &io_error);
	close_log(&statelog_fp, &io_error);
	close_log(&commands_fp, &io_error);
	fp = output_file("summary.json", false);
	fprintf(fp, "{\n  \"format\": \"angband-oracle-run@1\",\n");
	fprintf(fp, "  \"status\": %d,\n  \"seed\": %lu,\n", status,
		(unsigned long)borgh_seed);
	fprintf(fp, "  \"calendar\": \"fixed\",\n  \"stop_reason\": ");
	json_str(fp, reason);
	if (failure_text[0]) {
		fprintf(fp, ",\n  \"error\": ");
		json_str(fp, failure_text);
	}
	fprintf(fp, ",\n  \"game_turns\": %ld,\n  \"keys\": %lu,\n", (long)turn,
		keys_logged);
	fprintf(fp, "  \"player_turns\": %lu,\n  \"resting_turns\": %lu,\n  \"player_energy\": %lu,\n",
		player ? (unsigned long)(player->total_energy / 100) : 0UL,
		player ? (unsigned long)player->resting_turn : 0UL,
		player ? (unsigned long)player->total_energy : 0UL);
	fprintf(fp, "  \"commands\": %d,\n  \"race\": ", accepted_commands);
	json_str(fp, player && player->race ? player->race->name : "");
	fprintf(fp, ",\n  \"race_idx\": %u,\n  \"class\": ",
		player && player->race ? player->race->ridx : 0);
	json_str(fp, player && player->class ? player->class->name : "");
	fprintf(fp, ",\n  \"class_idx\": %u,\n",
		player && player->class ? player->class->cidx : 0);
	fprintf(fp, "  \"clevel\": %d,\n  \"max_clevel\": %d,\n",
		player ? player->lev : 0, player ? player->max_lev : 0);
	fprintf(fp, "  \"depth\": %d,\n  \"max_depth\": %d,\n",
		player ? player->depth : 0, player ? player->max_depth : 0);
	fprintf(fp, "  \"hp\": %d,\n  \"max_hp\": %d,\n  \"sp\": %d,\n  \"max_sp\": %d,\n",
		player ? player->chp : 0, player ? player->mhp : 0,
		player ? player->csp : 0, player ? player->msp : 0);
	fprintf(fp, "  \"dead\": %s,\n  \"death_cause\": ",
		player && player->is_dead ? "true" : "false");
	json_str(fp, player && player->is_dead ? player->died_from : "");
	fprintf(fp, ",\n  \"turn_cap\": %ld,\n  \"exact_turns\": %s,\n",
		opt_turns, opt_exact_turns ? "true" : "false");
	fprintf(fp, "  \"stop_level\": %d,\n  \"stop_depth\": %d,\n",
		opt_stop_level, opt_stop_depth);
	fprintf(fp, "  \"replay\": %s,\n  \"replayed_keys\": %d,\n",
		opt_keys ? "true" : "false", replay_pos);
	fprintf(fp, "  \"borg_init_seed_draw\": %s,\n",
		opt_keys && opt_borg_init_draw ? "true" : "false");
	fprintf(fp, "  \"game_rng\": {\"quick\": %s, \"quick_rng\": %lu, \"rng_index\": %lu, \"rng\": \"",
		Rand_quick ? "true" : "false", (unsigned long)Rand_value,
		(unsigned long)state_i);
	for (i = 0; i < RAND_DEG; i++) fprintf(fp, "%08lx", (unsigned long)STATE[i]);
	fprintf(fp, "\"},\n");
	fprintf(fp, "  \"options\": {");
	for (i = 0; i < option_count; i++) {
		fprintf(fp, "%s", i ? "," : "");
		json_str(fp, option_names[i]);
		fprintf(fp, ": %s", option_values[i] ? "true" : "false");
	}
	fprintf(fp, "},\n  \"game_options\": {");
	{
		bool first = true;
		for (i = 1; player && i < OPT_MAX; i++) {
			const char *name = option_name(i);
			if (!name) continue;
			fprintf(fp, "%s", first ? "" : ",");
			first = false;
			json_str(fp, name);
			fprintf(fp, ": %s", player->opts.opt[i] ? "true" : "false");
		}
	}
	fprintf(fp, "},\n");
	if (opt_start_depth) {
		fprintf(fp, "  \"synthetic\": true,\n  \"synthetic_contract\": \"borg-reborn-rs/synthetic-start@2\",\n");
		fprintf(fp, "  \"start_depth\": %d,\n  \"initial_depth\": %d,\n",
			opt_start_depth, initial_depth);
		fprintf(fp, "  \"initial_cave_depth\": %d,\n  \"initial_generation_pending\": %s,\n",
			initial_cave_depth, initial_generation_pending ? "true" : "false");
		fprintf(fp, "  \"initial_clevel\": %d,\n  \"initial_max_hp\": %d,\n  \"initial_max_sp\": %d,\n",
			initial_clevel, initial_max_hp, initial_max_sp);
		fprintf(fp, "  \"start_build\": \"%s\",\n", opt_start_build ? "record" : "birth");
		if (opt_start_build)
			fprintf(fp, "  \"start_build_sha256\": \"%s\",\n", start_build_sha256);
		fprintf(fp, "  \"dungeon_mode\": \"one_way\",\n");
	}
	if (opt_start_monsters) {
		fprintf(fp, "  \"start_monsters\": ");
		json_str(fp, opt_start_monsters);
		fprintf(fp, ",\n  \"start_monsters_requested\": %d,\n  \"start_monsters_placed\": %d,\n",
			start_monsters_requested, start_monsters_placed);
	}
	if (opt_world_name) {
		fprintf(fp, "  \"world\": ");
		json_str(fp, opt_world_name);
		fprintf(fp, ",\n");
	}
#ifdef ANGBAND_TRACE
	fprintf(fp, "  \"trace\": true,\n  \"trace_dir\": ");
	json_str(fp, getenv("ANGBAND_TRACE_DIR"));
	fprintf(fp, ",\n");
#else
	fprintf(fp, "  \"trace\": false,\n");
#endif
	fprintf(fp, "  \"loaded\": false\n}\n");
	if (ferror(fp) || fclose(fp)) io_error = true;
	if (io_error) {
		fprintf(stderr, "oracle: failed to write a run output\n");
		_exit(3);
	}
}

static void oracle_finish(const char *reason, int status)
{
	if (finished) _exit(status);
	finished = true;
	if (!opt_output) {
		fprintf(stderr, "oracle: no --output directory; cannot write summary\n");
		_exit(status ? status : 2);
	}
	write_summary(reason, status);
	/* _exit deliberately skips the normal save/quit hooks, not stdio flush. */
	if (fflush(stdout) || fflush(stderr)) _exit(3);
	_exit(status);
}

/* Inherited read-only message and per-key state observers. */
static void oracle_message(const char *str, uint16_t type)
{
	const unsigned char *c;
	if (!msglog_fp) return;
	fprintf(msglog_fp, "%lu %ld %u ", keys_logged, (long)turn, (unsigned)type);
	for (c = (const unsigned char *)str; c && *c; c++) {
		if (*c < 0x20 || *c == 0x7f || *c == '\\') fprintf(msglog_fp, "\\x%02x", *c);
		else fputc(*c, msglog_fp);
	}
	fputc('\n', msglog_fp);
}

#define FNV_OFFSET 0xcbf29ce484222325ULL
#define FNV_PRIME 0x100000001b3ULL

static void fnv_int(uint64_t *h, long v)
{
	uint32_t u = (uint32_t)v;
	int i;
	for (i = 0; i < 4; i++) {
		*h ^= (u >> (8 * i)) & 0xff;
		*h *= FNV_PRIME;
	}
}

static void fnv_object_fields(uint64_t *h, const struct object *obj)
{
	int i;
	if (!obj) {
		fnv_int(h, -1);
		return;
	}
	fnv_int(h, obj->kind ? (long)obj->kind->kidx : -1);
	fnv_int(h, obj->tval);
	fnv_int(h, obj->sval);
	fnv_int(h, obj->number);
	fnv_int(h, obj->pval);
	fnv_int(h, obj->ac);
	fnv_int(h, obj->to_h);
	fnv_int(h, obj->to_d);
	fnv_int(h, obj->to_a);
	fnv_int(h, obj->notice);
	for (i = 0; i < (int)OF_SIZE; i++) fnv_int(h, obj->flags[i]);
	for (i = 0; i < OBJ_MOD_MAX; i++) fnv_int(h, obj->modifiers[i]);
	for (i = 0; i < ELEM_MAX; i++) {
		fnv_int(h, obj->el_info[i].res_level);
		fnv_int(h, obj->el_info[i].flags);
	}
	fnv_int(h, obj->curses ? 1 : 0);
	if (obj->curses) {
		for (i = 0; i < z_info->curse_max; i++) {
			fnv_int(h, obj->curses[i].power);
			fnv_int(h, obj->curses[i].timeout);
		}
	}
}

static void gear_hashes(uint64_t *pack, uint64_t *equip, uint64_t *runes)
{
	struct object *obj;
	int i, n;
	*pack = FNV_OFFSET;
	*equip = FNV_OFFSET;
	*runes = FNV_OFFSET;
	for (obj = player->gear; obj; obj = obj->next) {
		int slot = equipped_item_slot(player->body, obj);
		uint64_t *h = slot < player->body.count ? equip : pack;
		fnv_int(h, slot);
		fnv_object_fields(h, obj);
		fnv_object_fields(h, obj->known);
	}
	if (player->obj_k) {
		n = max_runes();
		for (i = 0; i < n; i++)
			fnv_int(runes, player_knows_rune(player, i) ? 1 : 0);
	}
}

static void oracle_state(void)
{
	uint64_t ph, eh, rh;
	const struct object *obj;
	int i;
	bool any = false;
	if (!statelog_fp) return;
	if (!player || !player->timed) {
		fprintf(statelog_fp, "%ld -\n", (long)turn);
		return;
	}
	gear_hashes(&ph, &eh, &rh);
	fprintf(statelog_fp, "%ld %d,%d d%d/%d hp%d/%d sp%d/%d f%d au%ld xp%ld lv%d t",
		(long)turn, player->grid.x, player->grid.y, player->depth,
		player->max_depth, player->chp, player->mhp, player->csp, player->msp,
		player->timed[TMD_FOOD], (long)player->au, (long)player->exp, player->lev);
	for (i = 0; i < TMD_MAX; i++) {
		if (i == TMD_FOOD || !player->timed[i]) continue;
		fprintf(statelog_fp, "%s%d:%d", any ? "," : "", i, player->timed[i]);
		any = true;
	}
	if (!any) fputc('-', statelog_fp);
	fputs(" o", statelog_fp);
	any = false;
	for (obj = player->gear, i = 0; obj; obj = obj->next, i++) {
		if (!obj->timeout) continue;
		fprintf(statelog_fp, "%s%d:%d", any ? "," : "", i, obj->timeout);
		any = true;
	}
	if (!any) fputc('-', statelog_fp);
	fprintf(statelog_fp, " p%016llx e%016llx r%016llx\n",
		(unsigned long long)ph, (unsigned long long)eh, (unsigned long long)rh);
}

static void oracle_key(struct keypress k)
{
	keys_logged++;
	if (keylog_fp)
		fprintf(keylog_fp, "%ld %d %lx %x\n", (long)turn, (int)k.type,
			(unsigned long)k.code, (unsigned)k.mods);
	oracle_state();
	/* A death at the cap is still a death, not an ordinary turn-limit stop.
	 * take_hit() sets died_from before flushing "You die" and sets is_dead
	 * only after that input returns.  Do not cut off that fatal acknowledgment
	 * at a non-exact cap; no further game turn is allowed to start. */
	if (player && player->is_dead) oracle_finish("death", 0);
	if (opt_turns > 0 && turn >= opt_turns &&
		!(player && player->chp < 0 && player->died_from[0]))
		oracle_finish("turns", 0);
	if (opt_stop_level > 0 && player && player->lev >= opt_stop_level)
		oracle_finish("level", 0);
	if (opt_stop_depth > 0 && player && player->max_depth >= opt_stop_depth)
		oracle_finish("depth", 0);
}

static void oracle_tick(void)
{
	if (player && player->is_dead) oracle_finish("death", 0);
	if (opt_exact_turns && opt_turns > 0 && turn >= opt_turns)
		oracle_finish("turns", 0);
}

void borgh_setting(int index, const char *name, int value)
{
	(void)index; (void)name; (void)value;
}
void borgh_decision(uint32_t rng) { (void)rng; }
void borgh_rng(uint32_t rng) { (void)rng; }
bool borgh_synthetic_start(void) { return synthetic_start_authorized; }

static void load_script_stream(FILE *fp, const char *source)
{
	char buf[4096];
	int line = 0;
	size_t capacity = 0;
	while (fgets(buf, sizeof(buf), fp)) {
		size_t len;
		line++;
		len = strlen(buf);
		if (!strchr(buf, '\n') && !feof(fp)) oracle_fail("%s:%d: line is too long", source, line);
		if (len && buf[len - 1] == '\n') buf[--len] = '\0';
		if (len && buf[len - 1] == '\r') oracle_fail("%s:%d: CR line endings are not accepted", source, line);
		if (script_count == ORACLE_SCRIPT_MAX) oracle_fail("too many script lines");
		script_lines = grow_array(script_lines, &capacity, sizeof(*script_lines), script_count);
		script_lines[script_count].text = string_make(buf);
		script_lines[script_count].line = line;
		script_count++;
	}
	if (ferror(fp)) oracle_fail("cannot read command script %s", source);
}

static void load_script_path(const char *path)
{
	FILE *fp = fopen(path, "rb");
	if (!fp) oracle_fail("cannot open command script %s", path);
	load_script_stream(fp, path);
	if (fclose(fp)) oracle_fail("cannot close command script %s", path);
}

static void load_replay(const char *path)
{
	FILE *fp = fopen(path, "rb");
	char buf[512];
	int line = 0;
	size_t capacity = 0;
	if (!fp) oracle_fail("cannot open keys.log replay %s", path);
	while (fgets(buf, sizeof(buf), fp)) {
		char *copy, *argv[8];
		int argc;
		struct replay_entry *entry;
		line++;
		if (!strchr(buf, '\n') && !feof(fp)) oracle_fail("%s:%d: replay line too long", path, line);
		buf[strcspn(buf, "\n")] = '\0';
		if (strchr(buf, '\r')) oracle_fail("%s:%d: CR in replay", path, line);
		copy = string_make(buf);
		argc = tokenize(copy, argv, 8);
		if (argc != 4) oracle_fail("%s:%d: expected '<turn> <type> <hex-code> <hex-mods>'", path, line);
		if (replay_count == ORACLE_REPLAY_MAX) oracle_fail("too many replay keys");
		replay_entries = grow_array(replay_entries, &capacity, sizeof(*replay_entries), replay_count);
		entry = &replay_entries[replay_count++];
		entry->line = line;
		entry->turn = parse_long(argv[0], 0, LONG_MAX, "replay turn");
		entry->key.type = (ui_event_type)parse_long(argv[1], EVT_NONE, EVT_KBRD,
			"replay event type");
		entry->key.code = (keycode_t)parse_hex(argv[2], UINT32_MAX, "replay key code");
		entry->key.mods = (uint8_t)parse_hex(argv[3], UINT8_MAX, "replay modifiers");
		if (entry->key.type == EVT_KBRD && !entry->key.code)
			oracle_fail("%s:%d: zero is not a keyboard key", path, line);
		if (entry->key.type == EVT_NONE && (entry->key.code || entry->key.mods))
			oracle_fail("%s:%d: EVT_NONE must have zero code and modifiers", path, line);
		if (replay_count > 1 && entry->turn < entry[-1].turn)
			oracle_fail("%s:%d: replay turns go backwards", path, line);
		string_free(copy);
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("cannot read replay %s", path);
	if (!replay_count) oracle_fail("replay %s has no keys", path);
}

static struct keypress next_replay_key(void)
{
	struct replay_entry *entry;
	if (replay_pos == replay_count) oracle_fail("keys.log exhausted before a stop rule");
	entry = &replay_entries[replay_pos++];
	if (entry->turn != (long)turn) {
		oracle_fail("replay turn mismatch at input line %d: recorded %ld, engine %ld",
			entry->line, entry->turn, (long)turn);
	}
	return entry->key;
}

static struct keypress oracle_replay_inkey(int flush_first)
{
	(void)flush_first;
	return next_replay_key();
}

static void auto_add(keycode_t code)
{
	if (auto_len == ORACLE_AUTO_MAX) oracle_fail("internal birth script overflow");
	auto_script[auto_len++] = (struct keypress){ .type = EVT_KBRD, .code = code, .mods = 0 };
}

/* ui-birth.c:setup_menus indexes entries by ridx/cidx, not linked-list order. */
static int race_index(const char *name)
{
	struct player_race *r;
	for (r = races; r; r = r->next)
		if (streq(r->name, name)) return (int)r->ridx;
	oracle_fail("unknown race '%s'", name);
	return 0;
}

static int class_index(const char *name)
{
	struct player_class *c;
	for (c = classes; c; c = c->next)
		if (streq(c->name, name)) return (int)c->cidx;
	oracle_fail("unknown class '%s'", name);
	return 0;
}

static void resolve_birth(void)
{
	if (opt_race_name) opt_race = race_index(opt_race_name);
	if (opt_class_name) opt_class = class_index(opt_class_name);
	if (opt_race < 0 || opt_race >= 26 || opt_class < 0 || opt_class >= 26)
		oracle_fail("scripted birth race/class indices must be 0..25");
}

static void place_start_monsters(const char *spec)
{
	char *buf = string_make(spec);
	char *entry, *save = NULL;
	for (entry = strtok_r(buf, "+", &save); entry; entry = strtok_r(NULL, "+", &save)) {
		char *name, *colon = strchr(entry, ':'), *p;
		long count, dist = 6;
		struct monster_race *race;
		struct monster_group_info info = { 0, 0 };
		if (!colon || colon == entry) oracle_fail("start-monsters entry must be NAME:COUNT[:DIST]");
		*colon = '\0';
		name = entry;
		for (p = name; *p; p++) if (*p == '_') *p = ' ';
		count = strtol(colon + 1, &p, 10);
		if (*p == ':') dist = strtol(p + 1, &p, 10);
		if (*p || count < 1 || count > 100 || dist < 1 || dist > 40)
			oracle_fail("start-monsters needs COUNT 1..100 and DIST 1..40");
		race = lookup_monster(name);
		if (!race || !race->name || !streq(race->name, name))
			oracle_fail("no monster named exactly '%s'", name);
		start_monsters_requested += (int)count;
		while (count-- > 0) {
			int tries;
			bool placed = false;
			for (tries = 0; tries < 10; tries++) {
				struct loc grid;
				if (!scatter_ext(cave, &grid, 1, player->grid, (int)dist, true, square_isempty))
					break;
				if (place_new_monster(cave, grid, race, true, false, info, ORIGIN_DROP_WIZARD)) {
					start_monsters_placed++;
					placed = true;
					break;
				}
			}
			if (!placed) oracle_fail("could not place requested start monster '%s'", name);
		}
	}
	string_free(buf);
}

static void execute_line(const char *line, int source_line);

static void prepare_replay(void)
{
	resolve_birth();
	apply_options(false);
	if (opt_start_depth) {
		bool auto_more;
		if (opt_start_depth >= z_info->max_depth)
			oracle_fail("start-depth must be between 1 and max_depth-1");
		if (opt_start_build) synthetic_build_apply(opt_start_build, start_build_sha256);
		/* The synthetic start is only meaningful with these two one-way options
		 * (main-borgh's transition sets them). The case must declare them: this
		 * used to set them silently after the case's own option set, so a case
		 * could say one thing and be played with another (T2.27, finding F14). */
		if (!OPT(player, birth_force_descend) || !OPT(player, birth_no_recall))
			oracle_fail("start-depth requires the case to declare `option birth_force_descend true` "
				"and `option birth_no_recall true`; the synthetic start does not set them for it");
		player->max_depth = player->recall_depth = opt_start_depth;
		dungeon_change_level(player, opt_start_depth);
		auto_more = OPT(player, auto_more);
		option_set("auto_more", true);
		borgh_generate_start();
		event_signal(EVENT_MESSAGE_FLUSH);
		option_set("auto_more", auto_more);
		if (!cave || cave->depth != opt_start_depth || player->upkeep->generate_level)
			oracle_fail("synthetic cave generation did not complete");
		if (opt_start_monsters) place_start_monsters(opt_start_monsters);
		synthetic_start_authorized = true;
	} else if (opt_start_build || opt_start_monsters) {
		oracle_fail("start-build and start-monsters require start-depth");
	}
	if (!player || !player->race || !player->class ||
		player->race->ridx != (unsigned)opt_race || player->class->cidx != (unsigned)opt_class)
		oracle_fail("birth identity differs from requested race/class");
	if (opt_start_depth && (!cave || player->depth != opt_start_depth ||
		player->max_depth != opt_start_depth || !OPT(player, birth_force_descend) ||
		!OPT(player, birth_no_recall)))
		oracle_fail("synthetic start identity mismatch");
	initial_depth = player->depth;
	initial_cave_depth = cave ? cave->depth : 0;
	initial_generation_pending = player->upkeep->generate_level;
	initial_clevel = player->lev;
	initial_max_hp = player->mhp;
	initial_max_sp = player->msp;

	/* Setup commands occupy the declared boundary before the first replay key. */
	in_replay_setup = true;
	while (script_pos < script_count) {
		int pos = script_pos++;
		execute_line(script_lines[pos].text, script_lines[pos].line);
	}
	in_replay_setup = false;
	player->noscore |= ORACLE_NOSCORE_BORG;
	player->opts.delay_factor = 0;
	/* borg-init.c:borg_init:512-515 and the pinned Rust core make this one
	 * game-RNG draw for their private seed.  Its result is deliberately unused:
	 * replay needs the public game RNG state, not a Borg or its private RNG. */
	if (opt_borg_init_draw) (void)randint1(0x10000000);
	replay_active = true;
	inkey_hack = oracle_replay_inkey;
	/* The current inkey_ex() entered through the terminal before the hook was
	 * installed.  Queue only its first key; subsequent keys use inkey_hack. */
	{
		struct keypress key = next_replay_key();
		oracle_key(key);
		if (key.type != EVT_KBRD)
			oracle_fail("replay starts with EVT_NONE while a birth-boundary key is required");
		if (Term_keypress(key.code, key.mods)) oracle_fail("terminal key queue overflow");
	}
}

static void queue_key(struct keypress key, bool record)
{
	if (record) oracle_key(key);
	if (Term_keypress(key.code, key.mods)) oracle_fail("terminal key queue overflow");
}

static struct monster_race *exact_monster(const char *name)
{
	struct monster_race *race = lookup_monster(name);
	if (!race || !race->name || !streq(race->name, name))
		oracle_fail("no monster race named exactly '%s'", name);
	return race;
}

static struct object_kind *exact_kind(const char *name)
{
	char *copy = string_make(name), *colon = strchr(copy, ':');
	struct object_kind *found = NULL;
	int i;
	if (colon) {
		char *p;
		bool numeric = true;
		long tval;
		long sval;
		*colon++ = '\0';
		if (!*copy) numeric = false;
		for (p = copy; *p; p++) if (*p < '0' || *p > '9') numeric = false;
		if (numeric) {
			tval = parse_long(copy, 0, 255, "object tval");
			sval = parse_long(colon, 0, 255, "object sval");
			found = lookup_kind((int)tval, (int)sval);
			if (!found) oracle_fail("no object kind %ld:%ld", tval, sval);
			string_free(copy);
			return found;
		}
		tval = tval_find_idx(copy);
		if (tval >= 0) {
			for (i = 0; i < z_info->k_max; i++) {
				struct object_kind *kind = &k_info[i];
				char short_name[256];
				if (!kind->name || kind->tval != tval) continue;
				object_short_name(short_name, sizeof(short_name), kind->name);
				if (streq(short_name, colon)) {
					if (found) oracle_fail("ambiguous object kind '%s'", name);
					found = kind;
				}
			}
			if (!found) oracle_fail("no object kind '%s'", name);
			string_free(copy);
			return found;
		}
		*--colon = ':';
	}
	for (i = 0; i < z_info->k_max; i++) {
		struct object_kind *kind = &k_info[i];
		char short_name[256];
		if (!kind->name) continue;
		object_short_name(short_name, sizeof(short_name), kind->name);
		if (streq(short_name, name)) {
			if (found) oracle_fail("ambiguous object kind '%s'; use TVAL:NAME or TVAL:SVAL", name);
			found = kind;
		}
	}
	if (!found) oracle_fail("no object kind named exactly '%s'", name);
	string_free(copy);
	return found;
}

static struct loc parse_grid(char **argv, int first, int argc)
{
	struct loc grid;
	if (argc < first + 2) oracle_fail("missing y/x grid");
	grid.y = (int)parse_long(argv[first], 0, 32767, "grid y");
	grid.x = (int)parse_long(argv[first + 1], 0, 32767, "grid x");
	if (!cave || !square_in_bounds_fully(cave, grid))
		oracle_fail("grid %d,%d is outside the current level", grid.y, grid.x);
	return grid;
}

static void require_world(void)
{
	if (!player || !player->race || !player->class || !cave || !player->cave ||
		!character_generated || !character_dungeon)
		oracle_fail("scenario command requires a born character on an active level");
}

static struct object *new_scenario_object(const char *name, int count)
{
	struct object *obj;
	struct object_kind *kind = exact_kind(name);
	obj = object_new();
	object_prep(obj, kind, player->depth, RANDOMISE);
	if (count >= 0) {
		if (count < 1 || count > kind->base->max_stack)
			oracle_fail("object count must be 1..%d for '%s'", kind->base->max_stack, name);
		obj->number = (uint8_t)count;
	}
	obj->known = object_new();
	object_set_base_known(player, obj);
	obj->origin = ORIGIN_DROP_WIZARD;
	obj->origin_depth = convert_depth_to_origin(player->depth);
	return obj;
}

static void place_floor_object(struct object *obj, struct loc grid)
{
	bool note = true;
	if (!square_isobjectholding(cave, grid)) oracle_fail("grid cannot hold an object");
	if (!floor_carry(cave, grid, obj, &note)) oracle_fail("object placement failed");
	player->upkeep->update |= PU_UPDATE_VIEW | PU_MONSTERS;
	update_stuff(player);
}

static int chest_trap_value(const char *name)
{
	struct chest_trap *trap, *found = NULL;
	if (streq(name, "none")) return 0;
	/* Codes are unique; duplicate display names (the poison needles) are not. */
	for (trap = chest_traps; trap; trap = trap->next)
		if (streq(trap->code, name)) return trap->pval;
	for (trap = chest_traps; trap; trap = trap->next) if (streq(trap->name, name)) {
		if (found) oracle_fail("ambiguous chest trap name '%s'; use its code", name);
		found = trap;
	}
	if (!found) oracle_fail("unknown chest trap '%s'", name);
	return found->pval;
}

static void command_world(const char *name)
{
	char path[1024];
	FILE *fp;
	char buf[4096];
	int line = 0, i, x, y, width = -1, height = 0, player_y = -1, player_x = -1;
	int feats[256], modes[256];
	char **rows = NULL;
	size_t rows_capacity = 0;
	bool version_seen = false, in_map = false, ended = false;
	struct chunk *new_cave, *new_known, *old_cave, *old_known;
	if (OPT(player, birth_levels_persist))
		oracle_fail("world replacement does not support persistent-level games");
	if (!name || !*name || strchr(name, '/') || strchr(name, '\\') || strstr(name, ".."))
		oracle_fail("world name must be one path component");
	if (!opt_world_root || !*opt_world_root)
		oracle_fail("no world-root: give --world-root or a world-root command in the case");
	path_build(path, sizeof(path), opt_world_root, name);
	fp = fopen(path, "rb");
	if (!fp) oracle_fail("cannot open world %s", path);
	for (i = 0; i < 256; i++) feats[i] = -1, modes[i] = 0;
	while (fgets(buf, sizeof(buf), fp)) {
		char *copy, *argv[8];
		int argc;
		line++;
		if (!strchr(buf, '\n') && !feof(fp)) oracle_fail("%s:%d: world line too long", path, line);
		buf[strcspn(buf, "\n")] = '\0';
		if (strchr(buf, '\r')) oracle_fail("%s:%d: CR in world", path, line);
		if (ended) oracle_fail("%s:%d: content after world end", path, line);
		if (in_map) {
			size_t len = strlen(buf);
			if (streq(buf, "end")) {
				in_map = false;
				ended = true;
				continue;
			}
			if (!len || (width >= 0 && (int)len != width))
				oracle_fail("%s:%d: non-rectangular map", path, line);
			if (width < 0) width = (int)len;
			for (i = 0; i < (int)len; i++) {
				unsigned char c = (unsigned char)buf[i];
				if (c >= 128 || feats[c] < 0) oracle_fail("%s:%d: byte %u has no legend", path, line, c);
				if (modes[c] == 1) {
					if (player_y >= 0) oracle_fail("%s:%d: multiple player markers", path, line);
					player_y = height;
					player_x = i;
				}
			}
			rows = grow_array(rows, &rows_capacity, sizeof(*rows), height);
			rows[height++] = string_make(buf);
			continue;
		}
		copy = string_make(buf);
		argc = tokenize(copy, argv, 8);
		if (!argc || argv[0][0] == '#') {
			string_free(copy);
			continue;
		}
		if (streq(argv[0], "world")) {
			require_args(argc, 2, "world file version");
			if (version_seen) oracle_fail("%s:%d: duplicate world version", path, line);
			if (parse_long(argv[1], 1, 1, "world version") != 1) oracle_fail("bad world version");
			version_seen = true;
		} else if (streq(argv[0], "legend")) {
			int feat;
			unsigned char c;
			if (argc != 3 && argc != 4) oracle_fail("legend expects GLYPH TERRAIN [player|marked|plain]");
			if (strlen(argv[1]) != 1) oracle_fail("%s:%d: legend glyph is one ASCII byte", path, line);
			c = (unsigned char)argv[1][0];
			if (c >= 128 || feats[c] >= 0) oracle_fail("%s:%d: duplicate/non-ASCII legend glyph", path, line);
			feat = lookup_feat_code(argv[2]);
			if (feat < 0) oracle_fail("%s:%d: unknown terrain code '%s'", path, line, argv[2]);
			feats[c] = feat;
			if (argc == 4) {
				if (streq(argv[3], "player")) modes[c] = 1;
				else if (streq(argv[3], "marked")) modes[c] = 2;
				else if (!streq(argv[3], "plain")) oracle_fail("%s:%d: unknown marker '%s'", path, line, argv[3]);
			}
		} else if (streq(argv[0], "map")) {
			require_args(argc, 1, "map");
			if (!version_seen) oracle_fail("%s:%d: map precedes world version", path, line);
			in_map = true;
		} else {
			oracle_fail("%s:%d: unknown world directive '%s'", path, line, argv[0]);
		}
		string_free(copy);
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("cannot read world %s", path);
	if (!version_seen || !ended || width < 3 || height < 3 || width > 255 || height > 255 || player_y < 0)
		oracle_fail("world needs a 3..255 square map, end, and one player marker");
	for (y = 0; y < height; y++) {
		if (player_y == y && (player_x == 0 || player_y == 0 || player_x == width - 1 || player_y == height - 1))
			oracle_fail("player marker must be fully inside the map");
	}
	new_cave = cave_new(height, width);
	new_known = cave_new(height, width);
	new_cave->name = string_make(name);
	new_known->name = string_make(name);
	new_cave->depth = new_known->depth = player->depth;
	for (y = 0; y < height; y++) for (x = 0; x < width; x++) {
		unsigned char c = (unsigned char)rows[y][x];
		struct loc grid = loc(x, y);
		square_set_feat(new_cave, grid, feats[c]);
		if (modes[c] == 2) {
			sqinfo_on(square(new_cave, grid)->info, SQUARE_MARK);
			sqinfo_on(square(new_known, grid)->info, SQUARE_MARK);
			new_known->squares[y][x].feat = feats[c];
		}
	}
	old_cave = cave;
	old_known = player->cave;
	cave = new_cave;
	player->cave = new_known;
	player_place(new_cave, player, loc(player_x, player_y));
	if (old_known) cave_free(old_known);
	if (old_cave) cave_free(old_cave);
	player->upkeep->generate_level = false;
	player->upkeep->autosave = false;
	player->upkeep->update |= PU_BONUS | PU_UPDATE_VIEW | PU_MONSTERS | PU_INVEN;
	update_stuff(player);
	opt_world_name = string_make(name);
	for (i = 0; i < height; i++) string_free(rows[i]);
	mem_free(rows);
}

static void dump_bits(FILE *fp, const char *record, int index, const char *field,
	const bitflag *bits, int count)
{
	int i;
	fprintf(fp, "{\"record\":");
	json_str(fp, record);
	fprintf(fp, ",\"index\":%d,\"field\":", index);
	json_str(fp, field);
	fprintf(fp, ",\"value\":\"0x");
	for (i = count - 1; i >= 0; i--) fprintf(fp, "%02x", (unsigned)bits[i]);
	fprintf(fp, "\"}\n");
}

static void dump_options_command(void)
{
	static const bool defaults[] = {
		#define OP(a, b, c, d) d,
		#include "list-options.h"
		#undef OP
	};
	FILE *fp = output_file("options.jsonl", true);
	int i;
	for (i = 0; i < OPT_MAX; i++) {
		const char *name = option_name(i);
		if (!name) continue;
		fprintf(fp, "{\"record\":\"option\",\"index\":%d,\"name\":", i);
		json_str(fp, name);
		fprintf(fp, ",\"description\":");
		json_str(fp, option_desc(i));
		fprintf(fp, ",\"kind\":");
		json_str(fp, option_type_name(option_type(i)));
		fprintf(fp, ",\"default\":%s,\"page\":%d}\n", defaults[i] ? "true" : "false",
			option_type(i));
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("writing options.jsonl failed");
}

static void dump_graphics_command(void)
{
	FILE *fp;
	graphics_mode *mode;
	/* Only graphical upstream frontends initialize this list themselves. */
	if (!graphics_modes && !init_graphics_modes())
		oracle_fail("cannot initialize graphics modes");
	fp = output_file("graphics.jsonl", true);
	for (mode = graphics_modes; mode; mode = mode->pNext) {
		fprintf(fp, "{\"record\":\"graphics\",\"id\":%u,\"alphablend\":%u,\"overdrawRow\":%u,\"overdrawMax\":%u,\"cell_width\":%u,\"cell_height\":%u,\"path\":",
			mode->grafID, mode->alphablend, mode->overdrawRow, mode->overdrawMax,
			mode->cell_width, mode->cell_height);
		json_str(fp, mode->path);
		fprintf(fp, ",\"pref\":");
		json_str(fp, mode->pref);
		fprintf(fp, ",\"file\":");
		json_str(fp, mode->file);
		fprintf(fp, ",\"menuname\":");
		json_str(fp, mode->menuname);
		fprintf(fp, "}\n");
		if (!mode->pNext) break;
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("writing graphics.jsonl failed");
}

static void dump_data_command(const char *boundary)
{
	if (!oracle_dump_data(boundary, opt_output))
		oracle_fail("writing exhaustive data dump for %s failed", boundary);
}

/* The true end of init_angband() (T2.35, the M1 review's finding F22).  main.c runs
 * init_angband() and then textui_init(), and textui_init() begins with this status
 * event, before it loads a pref file, builds the keymap, the command list or the
 * knowledge menus.  No game state is touched between the two calls, so the first
 * such event is the boundary; a test checks that textui_init() still opens with it. */
#define ORACLE_TEXTUI_FIRST_STATUS "Loading basic pref file..."

static void oracle_init_status(game_event_type type, game_event_data *data, void *user)
{
	(void)type;
	(void)user;
	if (!data || !data->message.msg || !streq(data->message.msg, ORACLE_TEXTUI_FIRST_STATUS))
		return;
	if (init_capture_command) {
		bool object_capture = oracle_vec_obj_supported(init_capture_command);
		bool okay = object_capture
			? oracle_vec_obj(init_capture_command, opt_output)
			: oracle_vec_character(init_capture_command, opt_output);
		if (!okay) oracle_fail("after-init capture failed for '%s'", init_capture_command);
		accepted_commands++;
		if (commands_fp) fprintf(commands_fp, "%d %s\n", script_lines[0].line,
			init_capture_command);
		oracle_finish(object_capture ? "object-capture" : "character-capture", 0);
	}
	if (dump_init_requested && !dump_init_done) {
		dump_data_command("after-init");
		dump_init_done = true;
	}
}

void oracle_after_store_init(void)
{
	if (!dump_store_requested || dump_store_done) return;
	dump_data_command("after-store-init");
	dump_store_done = true;
}

static void dump_player_state(FILE *fp, const char *record, const struct player_state *s)
{
	int i;
#define STATE_INT(field) do { fprintf(fp, "{\"record\":\"%s\",\"field\":\"" #field "\",\"value\":%d}\n", record, s->field); } while (0)
	STATE_INT(speed); STATE_INT(num_blows); STATE_INT(num_shots); STATE_INT(num_moves);
	STATE_INT(ammo_mult); STATE_INT(ammo_tval); STATE_INT(ac); STATE_INT(dam_red);
	STATE_INT(perc_dam_red); STATE_INT(to_a); STATE_INT(to_h); STATE_INT(to_d);
	STATE_INT(see_infra); STATE_INT(cur_light); STATE_INT(heavy_wield);
	STATE_INT(heavy_shoot); STATE_INT(bless_wield); STATE_INT(cumber_armor);
#undef STATE_INT
	for (i = 0; i < STAT_MAX; i++) {
		fprintf(fp, "{\"record\":\"%s\",\"field\":\"stat_add\",\"index\":%d,\"value\":%d}\n", record, i, s->stat_add[i]);
		fprintf(fp, "{\"record\":\"%s\",\"field\":\"stat_ind\",\"index\":%d,\"value\":%d}\n", record, i, s->stat_ind[i]);
		fprintf(fp, "{\"record\":\"%s\",\"field\":\"stat_use\",\"index\":%d,\"value\":%d}\n", record, i, s->stat_use[i]);
		fprintf(fp, "{\"record\":\"%s\",\"field\":\"stat_top\",\"index\":%d,\"value\":%d}\n", record, i, s->stat_top[i]);
	}
	for (i = 0; i < SKILL_MAX; i++)
		fprintf(fp, "{\"record\":\"%s\",\"field\":\"skill\",\"index\":%d,\"value\":%d}\n", record, i, s->skills[i]);
	dump_bits(fp, record, 0, "flags", s->flags, OF_SIZE);
	dump_bits(fp, record, 0, "pflags", s->pflags, PF_SIZE);
	for (i = 0; i < ELEM_MAX; i++)
		fprintf(fp, "{\"record\":\"%s\",\"field\":\"element\",\"index\":%d,\"res_level\":%d,\"flags\":%lu}\n",
			record, i, s->el_info[i].res_level, (unsigned long)s->el_info[i].flags);
}

static void dump_player_command(void)
{
	FILE *fp = numbered_dump("player", &player_dump_sequence);
	int i;
	struct object *obj;
#define P_INT(field) do { fprintf(fp, "{\"record\":\"player\",\"field\":\"" #field "\",\"value\":%ld}\n", (long)player->field); } while (0)
#define P_LOC(field) do { fprintf(fp, "{\"record\":\"player\",\"field\":\"" #field "\",\"y\":%d,\"x\":%d}\n", player->field.y, player->field.x); } while (0)
	P_LOC(grid); P_LOC(old_grid);
	P_INT(hitdie); P_INT(expfact); P_INT(age); P_INT(ht); P_INT(wt); P_INT(au);
	P_INT(max_depth); P_INT(recall_depth); P_INT(depth); P_INT(max_lev); P_INT(lev);
	P_INT(max_exp); P_INT(exp); P_INT(exp_frac); P_INT(mhp); P_INT(chp); P_INT(chp_frac);
	P_INT(msp); P_INT(csp); P_INT(csp_frac); P_INT(word_recall); P_INT(deep_descent);
	P_INT(energy); P_INT(total_energy); P_INT(resting_turn); P_INT(food); P_INT(unignoring);
	P_INT(skip_cmd_coercion); P_INT(total_winner); P_INT(noscore); P_INT(is_dead); P_INT(wizard);
	P_INT(au_birth); P_INT(ht_birth); P_INT(wt_birth); P_LOC(noise_grid); P_INT(noise_falloff);
#undef P_INT
#undef P_LOC
	fprintf(fp, "{\"record\":\"identity\",\"full_name\":"); json_str(fp, player->full_name);
	fprintf(fp, ",\"died_from\":"); json_str(fp, player->died_from);
	fprintf(fp, ",\"history\":"); json_str(fp, player->history);
	fprintf(fp, ",\"race\":"); json_str(fp, player->race ? player->race->name : NULL);
	fprintf(fp, ",\"class\":"); json_str(fp, player->class ? player->class->name : NULL);
	fprintf(fp, ",\"shape\":"); json_str(fp, player->shape ? player->shape->name : NULL);
	fprintf(fp, "}\n");
	for (i = 0; i < STAT_MAX; i++) {
		fprintf(fp, "{\"record\":\"stat\",\"index\":%d,\"name\":", i);
		json_str(fp, stat_idx_to_name(i));
		fprintf(fp, ",\"max\":%d,\"cur\":%d,\"map\":%d,\"birth\":%d}\n",
			player->stat_max[i], player->stat_cur[i], player->stat_map[i], player->stat_birth[i]);
	}
	for (i = 0; i < TMD_MAX; i++) {
		fprintf(fp, "{\"record\":\"timed\",\"index\":%d,\"name\":", i);
		json_str(fp, timed_effects[i].name);
		fprintf(fp, ",\"value\":%d}\n", player->timed[i]);
	}
	for (i = 0; i < PY_MAX_LEVEL; i++)
		fprintf(fp, "{\"record\":\"hp-roll\",\"index\":%d,\"value\":%d}\n", i, player->player_hp[i]);
	for (i = 0; i < player->body.count; i++) {
		fprintf(fp, "{\"record\":\"slot\",\"index\":%d,\"type\":%d,\"name\":", i,
			player->body.slots[i].type);
		json_str(fp, player->body.slots[i].name);
		fprintf(fp, ",\"oidx\":%u}\n", player->body.slots[i].obj ? player->body.slots[i].obj->oidx : 0);
	}
	for (obj = player->gear; obj; obj = obj->next) {
		fprintf(fp, "{\"record\":\"gear\",\"oidx\":%u,\"kind\":", obj->oidx);
		json_str(fp, obj->kind ? obj->kind->name : NULL);
		fprintf(fp, ",\"tval\":%d,\"sval\":%d,\"number\":%d,\"pval\":%d,\"timeout\":%d,\"slot\":%d}\n",
			obj->tval, obj->sval, obj->number, obj->pval, obj->timeout,
			equipped_item_slot(player->body, obj));
	}
	dump_player_state(fp, "state", &player->state);
	dump_player_state(fp, "known_state", &player->known_state);
	for (i = 0; i < OPT_MAX; i++)
		fprintf(fp, "{\"record\":\"player-option\",\"index\":%d,\"value\":%d}\n", i, player->opts.opt[i]);
	fprintf(fp, "{\"record\":\"options-scalars\",\"hitpoint_warn\":%u,\"lazymove_delay\":%u,\"delay_factor\":%u,\"name_suffix\":%u}\n",
		player->opts.hitpoint_warn, player->opts.lazymove_delay, player->opts.delay_factor,
		player->opts.name_suffix);
	fprintf(fp, "{\"record\":\"body\",\"name\":");
	json_str(fp, player->body.name);
	fprintf(fp, ",\"count\":%d}\n", player->body.count);
	for (i = 0; i < player->class->magic.total_spells; i++)
		fprintf(fp, "{\"record\":\"spell\",\"index\":%d,\"flags\":%u,\"order\":%u}\n",
			i, player->spell_flags ? player->spell_flags[i] : 0,
			player->spell_order ? player->spell_order[i] : 0);
	for (i = 0; i < z_info->quest_max; i++) {
		struct quest *q = &player->quests[i];
		fprintf(fp, "{\"record\":\"quest\",\"index\":%u,\"name\":", q->index);
		json_str(fp, q->name);
		fprintf(fp, ",\"level\":%u,\"race\":", q->level);
		json_str(fp, q->race ? q->race->name : NULL);
		fprintf(fp, ",\"cur_num\":%d,\"max_num\":%d}\n", q->cur_num, q->max_num);
	}
	fprintf(fp, "{\"record\":\"history-list\",\"next\":%lu,\"length\":%lu}\n",
		(unsigned long)player->hist.next, (unsigned long)player->hist.length);
	for (i = 0; i < (int)player->hist.next; i++) {
		struct history_info *h = &player->hist.entries[i];
		fprintf(fp, "{\"record\":\"history\",\"index\":%d,\"turn\":%ld,\"dlev\":%d,\"clev\":%d,\"artifact\":%u,\"event\":",
			i, (long)h->turn, h->dlev, h->clev, h->a_idx);
		json_str(fp, h->event);
		fprintf(fp, "}\n");
		dump_bits(fp, "history-type", i, "type", h->type, HIST_SIZE);
	}
	for (obj = player->gear_k; obj; obj = obj->next) {
		fprintf(fp, "{\"record\":\"known-gear\",\"oidx\":%u,\"kind\":", obj->oidx);
		json_str(fp, obj->kind ? obj->kind->name : NULL);
		fprintf(fp, ",\"tval\":%d,\"sval\":%d,\"number\":%d,\"pval\":%d,\"timeout\":%d}\n",
			obj->tval, obj->sval, obj->number, obj->pval, obj->timeout);
	}
	for (i = 0; i < max_runes(); i++)
		fprintf(fp, "{\"record\":\"rune\",\"index\":%d,\"known\":%s}\n",
			i, player_knows_rune(player, i) ? "true" : "false");
	if (player->obj_k) {
		struct object *k = player->obj_k;
		fprintf(fp, "{\"record\":\"object-knowledge\",\"ac\":%d,\"to_a\":%d,\"to_h\":%d,\"to_d\":%d,\"dd\":%d,\"ds\":%d}\n",
			k->ac, k->to_a, k->to_h, k->to_d, k->dd, k->ds);
		dump_bits(fp, "object-knowledge", 0, "flags", k->flags, OF_SIZE);
		for (i = 0; i < OBJ_MOD_MAX; i++)
			fprintf(fp, "{\"record\":\"object-knowledge-modifier\",\"index\":%d,\"value\":%d}\n",
				i, k->modifiers[i]);
		for (i = 0; i < ELEM_MAX; i++)
			fprintf(fp, "{\"record\":\"object-knowledge-element\",\"index\":%d,\"res_level\":%d,\"flags\":%lu}\n",
				i, k->el_info[i].res_level, (unsigned long)k->el_info[i].flags);
	}
	{
		struct player_upkeep *u = player->upkeep;
#define U_INT(field) do { fprintf(fp, "{\"record\":\"upkeep\",\"field\":\"" #field "\",\"value\":%ld}\n", (long)u->field); } while (0)
		U_INT(playing); U_INT(autosave); U_INT(generate_level); U_INT(only_partial);
		U_INT(dropping); U_INT(energy_use); U_INT(new_spells); U_INT(notice);
		U_INT(update); U_INT(redraw); U_INT(command_wrk); U_INT(create_up_stair);
		U_INT(create_down_stair); U_INT(light_level); U_INT(arena_level); U_INT(resting);
		U_INT(running); U_INT(running_firststep); U_INT(total_weight); U_INT(inven_cnt);
		U_INT(equip_cnt); U_INT(quiver_cnt); U_INT(recharge_pow); U_INT(step_count);
#undef U_INT
		fprintf(fp, "{\"record\":\"upkeep-targets\",\"health_midx\":%d,\"monster_ridx\":%u,\"object_oidx\":%u,\"kind_kidx\":%u,\"path_y\":%d,\"path_x\":%d}\n",
			u->health_who ? u->health_who->midx : 0,
			u->monster_race ? u->monster_race->ridx : 0,
			u->object ? u->object->oidx : 0,
			u->object_kind ? u->object_kind->kidx : 0,
			u->path_dest.y, u->path_dest.x);
		for (i = 0; i <= z_info->pack_size; i++)
			fprintf(fp, "{\"record\":\"inventory-index\",\"index\":%d,\"oidx\":%u}\n",
				i, u->inven[i] ? u->inven[i]->oidx : 0);
		for (i = 0; i < z_info->quiver_size; i++)
			fprintf(fp, "{\"record\":\"quiver-index\",\"index\":%d,\"oidx\":%u}\n",
				i, u->quiver[i] ? u->quiver[i]->oidx : 0);
		for (i = 0; i < u->step_count; i++)
			fprintf(fp, "{\"record\":\"path-step\",\"index\":%d,\"direction\":%d}\n",
				i, u->steps ? u->steps[i] : 0);
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("writing player dump failed");
}

static void dump_object_line(FILE *fp, const struct object *obj, bool known)
{
	int i;
	struct effect *effect;
	fprintf(fp, "{\"record\":\"object\",\"oidx\":%u,\"known\":%s,\"kind\":", obj->oidx,
		known ? "true" : "false");
	json_str(fp, obj->kind ? obj->kind->name : NULL);
	fprintf(fp, ",\"artifact\":");
	json_str(fp, obj->artifact ? obj->artifact->name : NULL);
	fprintf(fp, ",\"ego\":");
	json_str(fp, obj->ego ? obj->ego->name : NULL);
	fprintf(fp, ",\"prev_oidx\":%u,\"next_oidx\":%u,\"known_oidx\":%u,\"y\":%d,\"x\":%d,\"tval\":%d,\"sval\":%d,\"pval\":%d,\"number\":%d,\"weight\":%d,\"to_h\":%d,\"to_d\":%d,\"to_a\":%d,\"ac\":%d,\"dd\":%d,\"ds\":%d,\"timeout\":%d,\"notice\":%lu,\"held_m_idx\":%d,\"mimicking_m_idx\":%d,\"origin\":%d,\"origin_depth\":%d,\"origin_race\":",
		obj->prev ? obj->prev->oidx : 0, obj->next ? obj->next->oidx : 0,
		obj->known ? obj->known->oidx : 0,
		obj->grid.y, obj->grid.x, obj->tval, obj->sval, obj->pval, obj->number,
		obj->weight, obj->to_h, obj->to_d, obj->to_a, obj->ac, obj->dd, obj->ds,
		obj->timeout, (unsigned long)obj->notice, obj->held_m_idx, obj->mimicking_m_idx,
		obj->origin, obj->origin_depth);
	json_str(fp, obj->origin_race ? obj->origin_race->name : NULL);
	fprintf(fp, ",\"activation\":");
	json_str(fp, obj->activation ? obj->activation->name : NULL);
	fprintf(fp, ",\"time_base\":%d,\"time_dice\":%d,\"time_sides\":%d,\"effect_msg\":",
		obj->time.base, obj->time.dice, obj->time.sides);
	json_str(fp, obj->effect_msg);
	fprintf(fp, ",\"note\":");
	json_str(fp, obj->note ? quark_str(obj->note) : "");
	fprintf(fp, "}\n");
	dump_bits(fp, "object-flags", obj->oidx, known ? "known" : "real", obj->flags, OF_SIZE);
	for (i = 0; i < OBJ_MOD_MAX; i++)
		fprintf(fp, "{\"record\":\"object-modifier\",\"oidx\":%u,\"known\":%s,\"index\":%d,\"value\":%d}\n",
			obj->oidx, known ? "true" : "false", i, obj->modifiers[i]);
	for (i = 0; i < ELEM_MAX; i++)
		fprintf(fp, "{\"record\":\"object-element\",\"oidx\":%u,\"known\":%s,\"index\":%d,\"res_level\":%d,\"flags\":%lu}\n",
			obj->oidx, known ? "true" : "false", i, obj->el_info[i].res_level,
			(unsigned long)obj->el_info[i].flags);
	if (obj->brands) for (i = 0; i < z_info->brand_max; i++) if (obj->brands[i])
		fprintf(fp, "{\"record\":\"object-brand\",\"oidx\":%u,\"known\":%s,\"index\":%d}\n",
			obj->oidx, known ? "true" : "false", i);
	if (obj->slays) for (i = 0; i < z_info->slay_max; i++) if (obj->slays[i])
		fprintf(fp, "{\"record\":\"object-slay\",\"oidx\":%u,\"known\":%s,\"index\":%d}\n",
			obj->oidx, known ? "true" : "false", i);
	if (obj->curses) for (i = 0; i < z_info->curse_max; i++) if (obj->curses[i].power || obj->curses[i].timeout)
		fprintf(fp, "{\"record\":\"object-curse\",\"oidx\":%u,\"known\":%s,\"index\":%d,\"power\":%d,\"timeout\":%d}\n",
			obj->oidx, known ? "true" : "false", i, obj->curses[i].power, obj->curses[i].timeout);
	for (effect = obj->effect; effect; effect = effect->next) {
		fprintf(fp, "{\"record\":\"object-effect\",\"oidx\":%u,\"known\":%s,\"index\":%u,\"y\":%d,\"x\":%d,\"subtype\":%d,\"radius\":%d,\"other\":%d,\"has_dice\":%s,\"msg\":",
			obj->oidx, known ? "true" : "false", effect->index, effect->y, effect->x,
			effect->subtype, effect->radius, effect->other, effect->dice ? "true" : "false");
		json_str(fp, effect->msg);
		fprintf(fp, "}\n");
	}
}

static void dump_level_command(void)
{
	FILE *fp = numbered_dump("level", &level_dump_sequence);
	int x, y, i;
	if (!cave) oracle_fail("no level to dump");
	fprintf(fp, "{\"record\":\"level\",\"format\":\"oracle-level@1\",\"name\":");
	json_str(fp, cave->name);
	fprintf(fp, ",\"turn\":%ld,\"depth\":%d,\"height\":%d,\"width\":%d,\"feeling\":%u,\"feeling_squares\":%u,\"obj_rating\":%lu,\"mon_rating\":%lu,\"good_item\":%s}\n",
		(long)cave->turn, cave->depth, cave->height, cave->width, cave->feeling,
		cave->feeling_squares, (unsigned long)cave->obj_rating,
		(unsigned long)cave->mon_rating, cave->good_item ? "true" : "false");
	for (y = 0; y < cave->height; y++) for (x = 0; x < cave->width; x++) {
		struct loc grid = loc(x, y);
		const struct square *sq = square(cave, grid);
		struct object *obj = square_object(cave, grid);
		struct trap *trap = square_trap(cave, grid);
		fprintf(fp, "{\"record\":\"square\",\"y\":%d,\"x\":%d,\"feat\":%d,\"code\":", y, x, sq->feat);
		json_str(fp, get_feat_code_name(sq->feat));
		fprintf(fp, ",\"light\":%d,\"mon\":%d,\"oidx\":%u,\"trap\":", sq->light, sq->mon,
			obj ? obj->oidx : 0);
		if (trap) fprintf(fp, "%d", trap->t_idx); else fprintf(fp, "0");
		fprintf(fp, "}\n");
		dump_bits(fp, "square-info", y * cave->width + x, "info", sq->info, SQUARE_SIZE);
		if (player->cave && player->cave->height == cave->height &&
			player->cave->width == cave->width) {
			const struct square *known_sq = square(player->cave, grid);
			fprintf(fp, "{\"record\":\"known-square\",\"y\":%d,\"x\":%d,\"feat\":%d,\"light\":%d,\"mon\":%d}\n",
				y, x, known_sq->feat, known_sq->light, known_sq->mon);
			dump_bits(fp, "known-square-info", y * cave->width + x, "info",
				known_sq->info, SQUARE_SIZE);
		}
	}
	for (i = 1; i < cave->obj_max; i++) {
		struct object *real = cave->objects[i];
		struct object *known = player->cave && i < player->cave->obj_max ?
			player->cave->objects[i] : NULL;
		if (real) dump_object_line(fp, real, false);
		if (!known && real) known = real->known;
		if (known) dump_object_line(fp, known, true);
	}
	for (i = 1; i < cave_monster_max(cave); i++) {
		struct monster *mon = cave_monster(cave, i);
		if (!mon->race) continue;
		fprintf(fp, "{\"record\":\"monster\",\"midx\":%d,\"race\":", mon->midx);
		json_str(fp, mon->race->name);
		fprintf(fp, ",\"original_race\":");
		json_str(fp, mon->original_race ? mon->original_race->name : NULL);
		fprintf(fp, ",\"y\":%d,\"x\":%d,\"hp\":%d,\"maxhp\":%d,\"mspeed\":%u,\"energy\":%u,\"cdis\":%u,\"attr\":%u,\"held_oidx\":%u,\"mimicked_oidx\":%u,\"min_range\":%u,\"best_range\":%u}\n",
			mon->grid.y, mon->grid.x, mon->hp, mon->maxhp, mon->mspeed, mon->energy,
			mon->cdis, mon->attr, mon->held_obj ? mon->held_obj->oidx : 0,
			mon->mimicked_obj ? mon->mimicked_obj->oidx : 0, mon->min_range, mon->best_range);
		dump_bits(fp, "monster-flags", mon->midx, "mflag", mon->mflag, MFLAG_SIZE);
		dump_bits(fp, "monster-known-player", mon->midx, "flags",
			mon->known_pstate.flags, OF_SIZE);
		dump_bits(fp, "monster-known-player", mon->midx, "pflags",
			mon->known_pstate.pflags, PF_SIZE);
		fprintf(fp, "{\"record\":\"monster-target\",\"midx\":%d,\"y\":%d,\"x\":%d,\"target_midx\":%d}\n",
			mon->midx, mon->target.grid.y, mon->target.grid.x, mon->target.midx);
		for (x = 0; x < MON_TMD_MAX; x++)
			fprintf(fp, "{\"record\":\"monster-timed\",\"midx\":%d,\"index\":%d,\"value\":%d}\n",
				mon->midx, x, mon->m_timed[x]);
		for (x = 0; x < GROUP_MAX; x++)
			fprintf(fp, "{\"record\":\"monster-group\",\"midx\":%d,\"group\":%d,\"index\":%d,\"role\":%d}\n",
				mon->midx, x, mon->group_info[x].index, mon->group_info[x].role);
		for (x = 0; x < ELEM_MAX; x++)
			fprintf(fp, "{\"record\":\"monster-known-resist\",\"midx\":%d,\"element\":%d,\"value\":%d}\n",
				mon->midx, x, mon->known_pstate.res_level[x]);
		if (mon->heatmap.grids) for (y = 0; y < cave->height; y++)
			if (mon->heatmap.grids[y]) for (x = 0; x < cave->width; x++)
				fprintf(fp, "{\"record\":\"monster-heatmap\",\"midx\":%d,\"y\":%d,\"x\":%d,\"value\":%u}\n",
					mon->midx, y, x, mon->heatmap.grids[y][x]);
	}
	for (y = 0; y < cave->height; y++) for (x = 0; x < cave->width; x++) {
		struct trap *trap = square_trap(cave, loc(x, y));
		for (; trap; trap = trap->next) {
			fprintf(fp, "{\"record\":\"trap\",\"y\":%d,\"x\":%d,\"t_idx\":%u,\"kind\":",
				y, x, trap->t_idx);
			json_str(fp, trap->kind ? trap->kind->name : NULL);
			fprintf(fp, ",\"power\":%u,\"timeout\":%u}\n", trap->power, trap->timeout);
			dump_bits(fp, "trap-flags", y * cave->width + x, "flags", trap->flags, TRF_SIZE);
		}
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("writing level dump failed");
}

static void set_player_field(const char *field, const char *value)
{
	long v;
	if (strncmp(field, "option:", 7) == 0) {
		if (!field[7] || !option_set(field + 7, parse_bool(value)))
			oracle_fail("unknown option '%s'", field + 7);
		return;
	}
	if (strncmp(field, "stat:", 5) == 0) {
		int stat = stat_name_to_idx(field + 5);
		if (stat < 0 || !streq(field + 5, stat_idx_to_name(stat)))
			oracle_fail("unknown base stat '%s'", field + 5);
		v = parse_long(value, 3, 118, "base stat");
		player->stat_max[stat] = player->stat_cur[stat] = player->stat_birth[stat] = (int16_t)v;
	} else if (strncmp(field, "timed:", 6) == 0) {
		int timed = timed_name_to_idx(field + 6);
		if (timed < 0 || !timed_effects[timed].name || !streq(field + 6, timed_effects[timed].name))
			oracle_fail("unknown timed state '%s'", field + 6);
		v = parse_long(value, 0, 32767, "timed state");
		(void)player_set_timed(player, timed, (int)v, false, false);
		if (player->timed[timed] != v) oracle_fail("timed state was not set");
		return;
	} else if (streq(field, "level")) {
		v = parse_long(value, 1, PY_MAX_LEVEL, "level");
		player->lev = player->max_lev = (int16_t)v;
	} else if (streq(field, "experience")) {
		v = parse_long(value, 0, INT32_MAX, "experience");
		player->exp = player->max_exp = (int32_t)v;
	} else if (streq(field, "hp") || streq(field, "hit-points")) {
		v = parse_long(value, 0, 32767, "hit points");
		player->chp = (int16_t)v;
	} else if (streq(field, "max-hp") || streq(field, "max-hit-points")) {
		v = parse_long(value, 1, 32767, "maximum hit points");
		player->mhp = (int16_t)v;
	} else if (streq(field, "sp") || streq(field, "mana-points")) {
		v = parse_long(value, 0, 32767, "mana points");
		player->csp = (int16_t)v;
	} else if (streq(field, "max-sp") || streq(field, "max-mana-points")) {
		v = parse_long(value, 0, 32767, "maximum mana points");
		player->msp = (int16_t)v;
	} else {
		oracle_fail("unsupported set-player field '%s'", field);
	}
	player->upkeep->update |= PU_BONUS | PU_HP | PU_MANA | PU_SPELLS | PU_INVEN;
	update_stuff(player);
}

static void execute_line(const char *text, int source_line)
{
	char *raw = string_make(text), *copy = string_make(text), *argv[32];
	int argc = tokenize(copy, argv, 32);
	const char *cmd;
	if (!argc) { string_free(raw); string_free(copy); return; }
	cmd = argv[0];
	if (verbose) printf("test-docmd: %s\n", raw);
	if (cmd[0] == '#') {
		accepted_commands++;
		if (commands_fp) fprintf(commands_fp, "%d %s\n", source_line, raw);
		string_free(raw);
		string_free(copy);
		return;
	}
	if (in_replay_setup && (streq(cmd, "key") || streq(cmd, "player-birth")))
		oracle_fail("script line %d: %s is not a replay setup command", source_line, cmd);

	if (streq(cmd, "noop")) {
		require_args(argc, 1, "noop");
	} else if (streq(cmd, "key")) {
		keycode_t code;
		require_args(argc, 2, "key");
		if (streq(argv[1], "left")) code = ARROW_LEFT;
		else if (streq(argv[1], "right")) code = ARROW_RIGHT;
		else if (streq(argv[1], "up")) code = ARROW_UP;
		else if (streq(argv[1], "down")) code = ARROW_DOWN;
		else if (streq(argv[1], "space")) code = ' ';
		else if (streq(argv[1], "enter")) code = '\n';
		else if (streq(argv[1], "escape")) code = ESCAPE;
		else if (strncmp(argv[1], "C-", 2) == 0 && strlen(argv[1]) == 3) code = KTRL(argv[1][2]);
		else if (strncmp(argv[1], "0x", 2) == 0) code = (keycode_t)parse_hex(argv[1] + 2, UINT32_MAX, "key code");
		else if (strlen(argv[1]) == 1) code = (unsigned char)argv[1][0];
		else oracle_fail("unknown key name '%s'", argv[1]);
		if (!code) oracle_fail("zero is not a key");
		pending_key = (struct keypress){ .type = EVT_KBRD, .code = code, .mods = 0 };
		pending_key_valid = true;
	} else if (streq(cmd, "quit")) {
		require_args(argc, 1, "quit");
		accepted_commands++;
		if (commands_fp) fprintf(commands_fp, "%d %s\n", source_line, raw);
		oracle_finish("quit", 0);
	} else if (streq(cmd, "verbose")) {
		if (argc > 2) oracle_fail("verbose expects zero arguments or 0|1");
		verbose = argc == 1 ? true : parse_long(argv[1], 0, 1, "verbose") != 0;
		printf("cmd-verbose: %s\n", verbose ? "on" : "off");
	} else if (streq(cmd, "version?")) {
		require_args(argc, 1, "version?");
		printf("cmd-version: %s\n", buildid);
	} else if (streq(cmd, "player-birth")) {
		const char *race_name = argc >= 2 ? argv[1] : "Human";
		const char *class_name = argc == 3 ? argv[2] : "Warrior";
		struct player_race *r = NULL;
		struct player_class *c = NULL;
		if (argc > 3) oracle_fail("player-birth expects [RACE [CLASS]]");
		for (r = races; r; r = r->next) if (streq(race_name, r->name)) break;
		for (c = classes; c; c = c->next) if (streq(class_name, c->name)) break;
		if (!r) oracle_fail("player-birth: bad race '%s'", race_name);
		if (!c) oracle_fail("player-birth: bad class '%s'", class_name);
		player_generate(player, r, c, false);
	} else if (streq(cmd, "player-class?")) {
		require_args(argc, 1, "player-class?");
		if (!player->class) oracle_fail("player-class? before birth");
		printf("player-class: %s\n", player->class->name);
	} else if (streq(cmd, "player-race?")) {
		require_args(argc, 1, "player-race?");
		if (!player->race) oracle_fail("player-race? before birth");
		printf("player-race: %s\n", player->race->name);
	} else if (streq(cmd, "gen")) {
		int depth;
		require_world();
		require_args(argc, 2, "gen");
		depth = (int)parse_long(argv[1], 0, z_info->max_depth - 1, "generation depth");
		dungeon_change_level(player, depth);
		borgh_generate_start();
		if (!cave || cave->depth != depth || player->depth != depth ||
			player->upkeep->generate_level)
			oracle_fail("gen %d did not complete", depth);
	} else if (streq(cmd, "dump-level")) {
		require_args(argc, 1, "dump-level");
		dump_level_command();
	} else if (streq(cmd, "dump-data")) {
		require_args(argc, 2, "dump-data");
		if (streq(argv[1], "after-store-init")) {
			if (!dump_store_done) oracle_fail("after-store-init dump was not captured at its boundary");
		} else if (streq(argv[1], "after-init")) {
			if (!dump_init_done) oracle_fail("after-init dump was not captured at its boundary");
		} else if (streq(argv[1], "after-textui-init")) {
			/* Wherever this command stands in the script: after textui_init(), so with
			 * the pref files, the keymap and the knowledge menus loaded, and before
			 * birth unless the script has played it. */
			dump_data_command("after-textui-init");
		} else {
			oracle_fail("dump-data boundary must be after-store-init, after-init or after-textui-init");
		}
	} else if (streq(cmd, "dump-options")) {
		require_args(argc, 1, "dump-options");
		dump_options_command();
	} else if (streq(cmd, "dump-graphics")) {
		require_args(argc, 1, "dump-graphics");
		dump_graphics_command();
	} else if (streq(cmd, "dump-player")) {
		require_args(argc, 1, "dump-player");
		if (!player || !player->race || !player->class || !player->timed)
			oracle_fail("dump-player requires a born character");
		dump_player_command();
	} else if (streq(cmd, "world")) {
		require_world();
		require_args(argc, 2, "world");
		command_world(argv[1]);
	} else if (streq(cmd, "place-player")) {
		struct loc grid;
		require_world();
		require_args(argc, 3, "place-player");
		grid = parse_grid(argv, 1, argc);
		if (!square_isempty(cave, grid)) oracle_fail("place-player grid is not suitable");
		square_set_mon(cave, player->grid, 0);
		player_place(cave, player, grid);
		player->upkeep->update |= PU_UPDATE_VIEW | PU_MONSTERS;
		update_stuff(player);
	} else if (streq(cmd, "place-monster")) {
		struct loc grid;
		struct monster_race *race;
		struct monster_group_info info = { 0, 0 };
		bool sleep;
		require_world();
		require_args(argc, 5, "place-monster");
		race = exact_monster(argv[1]);
		grid = parse_grid(argv, 2, argc);
		if (streq(argv[4], "awake")) sleep = false;
		else if (streq(argv[4], "asleep")) sleep = true;
		else oracle_fail("place-monster sleep state must be awake or asleep");
		if (!place_new_monster(cave, grid, race, sleep, false, info, ORIGIN_DROP_WIZARD))
			oracle_fail("cannot place monster '%s' at %d,%d", race->name, grid.y, grid.x);
		player->upkeep->update |= PU_UPDATE_VIEW | PU_MONSTERS;
		update_stuff(player);
	} else if (streq(cmd, "place-object")) {
		struct loc grid;
		int count = -1;
		require_world();
		if (argc != 4 && argc != 5) oracle_fail("place-object expects KIND Y X [COUNT]");
		grid = parse_grid(argv, 2, argc);
		if (argc == 5) count = (int)parse_long(argv[4], 1, 255, "object count");
		place_floor_object(new_scenario_object(argv[1], count), grid);
	} else if (streq(cmd, "place-trap")) {
		struct trap_kind *kind = NULL;
		struct loc grid;
		int i;
		require_world();
		require_args(argc, 4, "place-trap");
		grid = parse_grid(argv, 2, argc);
		for (i = 0; i < z_info->trap_max; i++) if (trap_info[i].name &&
			(streq(trap_info[i].name, argv[1]) || streq(trap_info[i].desc, argv[1]))) {
			if (kind) oracle_fail("ambiguous trap '%s'", argv[1]);
			kind = &trap_info[i];
		}
		if (!kind) oracle_fail("unknown trap '%s'", argv[1]);
		if (square_trap_specific(cave, grid, kind->tidx)) oracle_fail("trap already present");
		if (trf_has(kind->flags, TRF_TRAP) && !square_player_trap_allowed(cave, grid))
			oracle_fail("grid cannot hold player trap '%s'", argv[1]);
		place_trap(cave, grid, kind->tidx, cave->depth);
		if (!square_trap_specific(cave, grid, kind->tidx)) oracle_fail("trap placement failed");
	} else if (streq(cmd, "place-chest")) {
		struct object *obj;
		struct loc grid;
		require_world();
		if (argc != 4 && argc != 5) oracle_fail("place-chest expects KIND Y X [TRAP]");
		grid = parse_grid(argv, 2, argc);
		obj = new_scenario_object(argv[1], 1);
		if (!tval_is_chest(obj)) oracle_fail("place-chest kind is not a chest");
		obj->pval = argc == 5 ? (int16_t)chest_trap_value(argv[4]) : (int16_t)pick_chest_traps(obj);
		obj->known->pval = obj->pval;
		place_floor_object(obj, grid);
	} else if (streq(cmd, "set-player")) {
		require_world();
		require_args(argc, 3, "set-player");
		set_player_field(argv[1], argv[2]);
	} else if (streq(cmd, "give-object")) {
		struct object *obj;
		int count = -1;
		require_world();
		if (argc != 2 && argc != 3) oracle_fail("give-object expects KIND [COUNT]");
		if (argc == 3) count = (int)parse_long(argv[2], 1, 255, "object count");
		obj = new_scenario_object(argv[1], count);
		if (inven_carry_num(player, obj) != obj->number) oracle_fail("inventory cannot carry requested object stack");
		inven_carry(player, obj, true, false);
	} else if (streq(cmd, "equip-object")) {
		struct object *obj;
		int slot, natural;
		require_world();
		require_args(argc, 3, "equip-object");
		for (slot = 0; slot < player->body.count; slot++)
			if (streq(player->body.slots[slot].name, argv[1])) break;
		if (slot == player->body.count) oracle_fail("unknown equipment slot '%s'", argv[1]);
		if (player->body.slots[slot].obj) oracle_fail("equipment slot '%s' is occupied", argv[1]);
		obj = new_scenario_object(argv[2], 1);
		natural = wield_slot(obj);
		if (natural < 0 || natural >= player->body.count ||
			player->body.slots[natural].type != player->body.slots[slot].type)
			oracle_fail("object '%s' cannot go in slot '%s'", argv[2], argv[1]);
		if (inven_carry_num(player, obj) != 1) oracle_fail("no inventory slot for equipped object");
		inven_carry(player, obj, false, false);
		inven_wield(obj, slot);
		player->upkeep->energy_use = 0; /* setup does not consume a game turn */
	} else if (oracle_vec_cave_supported(cmd)) {
		require_args(argc, 1, cmd);
		if (!oracle_vec_cave(cmd, opt_output))
			oracle_fail("vector capture failed for '%s'", cmd);
	} else if (oracle_vec_z_supported(cmd)) {
		require_args(argc, 1, cmd);
		if (!oracle_vec_z(cmd, opt_output))
			oracle_fail("vector capture failed for '%s'", cmd);
	} else if (oracle_vec_data_supported(cmd)) {
		require_args(argc, 1, cmd);
		if (!oracle_vec_data(cmd, opt_output))
			oracle_fail("vector capture failed for '%s'", cmd);
	} else {
		oracle_fail("script line %d: unknown command '%s'", source_line, cmd);
	}
	accepted_commands++;
	if (commands_fp) fprintf(commands_fp, "%d %s\n", source_line, raw);
	string_free(raw);
	string_free(copy);
}

static void scan_init_boundary_requests(void)
{
	int i;
	for (i = 0; i < script_count; i++) {
		char *copy = string_make(script_lines[i].text), *argv[32];
		int argc = tokenize(copy, argv, 32);
		if (argc == 2 && streq(argv[0], "dump-data") && streq(argv[1], "after-store-init"))
			dump_store_requested = true;
		if (argc == 2 && streq(argv[0], "dump-data") && streq(argv[1], "after-init"))
			dump_init_requested = true;
		if (argc > 0 && (oracle_vec_obj_supported(argv[0])
			|| oracle_vec_character_supported(argv[0]))) {
			if (argc != 1 || script_count != 1 || opt_keys)
				oracle_fail("%s must be the sole command in a fresh capture", argv[0]);
			init_capture_command = string_make(argv[0]);
		}
		string_free(copy);
	}
	if (dump_init_requested || init_capture_command)
		event_add_handler(EVENT_INITSTATUS, oracle_init_status, NULL);
}

static void term_event(bool wait)
{
	if (!wait) return;
	if (player && player->is_dead) oracle_finish("death", 0);
	if (options_pending) {
		/* The option set is applied before any key is delivered, a queued scripted
		 * key included (SPEC section 2; this used to come second, T2.27).  Replay
		 * options precede the automatic birth keys, except the synthetic
		 * transition's two one-way options.  prepare_replay() applies the complete
		 * set after birth, before setup and the first recorded key. */
		apply_options(true);
		return;
	}
	if (pending_key_valid) {
		struct keypress key = pending_key;
		pending_key_valid = false;
		queue_key(key, !opt_keys && character_generated && character_dungeon);
		return;
	}
	if (opt_keys) {
		if (auto_pos < auto_len) {
			struct keypress key = auto_script[auto_pos++];
			if (key.code == ORACLE_AUTO_START) {
				prepare_replay();
				return;
			}
			if (key.code == ORACLE_AUTO_RACE || key.code == ORACLE_AUTO_CLASS) {
				int index;
				resolve_birth();
				index = key.code == ORACLE_AUTO_RACE ? opt_race : opt_class;
				/* Index zero is the menu's existing default: just accept it. */
				if (!index) return;
				key.code = all_letters_nohjkl[index];
			}
			queue_key(key, false);
			return;
		}
		if (replay_active)
			oracle_fail("replay returned EVT_NONE while the engine required a real key");
		oracle_fail("internal replay startup did not reach its start marker");
	}
	if (script_pos == script_count) oracle_fail("command script ended before quit or another stop rule");
	{
		int pos = script_pos++;
		execute_line(script_lines[pos].text, script_lines[pos].line);
	}
}

typedef struct term_data term_data;
struct term_data { term t; };
static term_data td;

static errr term_xtra_oracle(int n, int v)
{
	if (verbose) {
		switch (n) {
		case TERM_XTRA_CLEAR: printf("term-xtra-clear %d\n", v); break;
		case TERM_XTRA_NOISE: printf("term-xtra-noise %d\n", v); break;
		case TERM_XTRA_FRESH: printf("term-xtra-fresh %d\n", v); break;
		case TERM_XTRA_SHAPE: printf("term-xtra-shape %d\n", v); break;
		case TERM_XTRA_ALIVE: printf("term-xtra-alive %d\n", v); break;
		case TERM_XTRA_EVENT: printf("term-xtra-event %d\n", v); break;
		case TERM_XTRA_FLUSH: printf("term-xtra-flush %d\n", v); break;
		case TERM_XTRA_DELAY: printf("term-xtra-delay %d\n", v); break;
		case TERM_XTRA_REACT: printf("term-xtra-react\n"); break;
		default: printf("term-xtra-unknown %d %d\n", n, v); break;
		}
	}
	if (n == TERM_XTRA_EVENT) term_event(v != 0);
	return 0;
}

static errr term_curs_oracle(int x, int y)
{
	if (verbose) printf("term-curs %d %d\n", x, y);
	return 0;
}
static errr term_wipe_oracle(int x, int y, int n)
{
	if (verbose) printf("term-wipe %d %d %d\n", x, y, n);
	return 0;
}
static errr term_text_oracle(int x, int y, int n, int a, const wchar_t *s)
{
	if (verbose) {
		char str[256];
		wcstombs(str, s, sizeof(str) - 1);
		str[sizeof(str) - 1] = '\0';
		printf("term-text %d %d %d %02x %s\n", x, y, n, a, str);
	}
	return 0;
}
static void term_init_oracle(term *t) { if (verbose) printf("term-init %s\n", buildid); }
static void term_nuke_oracle(term *t) { if (verbose) printf("term-end\n"); }

static void term_data_link(int i)
{
	term *t = &td.t;
	term_init(t, 80, 24, 256);
	t->init_hook = term_init_oracle;
	t->nuke_hook = term_nuke_oracle;
	t->xtra_hook = term_xtra_oracle;
	t->curs_hook = term_curs_oracle;
	t->wipe_hook = term_wipe_oracle;
	t->text_hook = term_text_oracle;
	t->data = &td;
	Term_activate(t);
	angband_term[i] = t;
}

static void case_directive(char *line, const char *source, int line_number)
{
	char *argv[16];
	int argc = tokenize(line, argv, 16);
	const char *cmd;
	if (!argc || argv[0][0] == '#') return;
	cmd = argv[0];
	if (streq(cmd, "seed")) {
		require_args(argc, 2, "seed"); parse_seed(argv[1]);
	} else if (streq(cmd, "race") || streq(cmd, "class")) {
		char *end;
		long index;
		require_args(argc, 2, cmd);
		index = strtol(argv[1], &end, 10);
		if (*argv[1] && !*end) {
			if (index < 0 || index > 25) oracle_fail("%s index out of range", cmd);
			if (streq(cmd, "race")) opt_race = (int)index; else opt_class = (int)index;
		} else if (streq(cmd, "race")) {
			set_path(&opt_race_name, argv[1], false);
		} else {
			set_path(&opt_class_name, argv[1], false);
		}
	} else if (streq(cmd, "keys")) {
		require_args(argc, 2, "keys"); set_path(&opt_keys, argv[1], true);
	} else if (streq(cmd, "turns")) {
		require_args(argc, 2, "turns"); opt_turns = parse_long(argv[1], 0, LONG_MAX, "turn cap");
	} else if (streq(cmd, "exact-turns")) {
		require_args(argc, 2, "exact-turns"); opt_exact_turns = parse_bool(argv[1]);
	} else if (streq(cmd, "stop-level") || streq(cmd, "clev")) {
		require_args(argc, 2, cmd); opt_stop_level = (int)parse_long(argv[1], 0, PY_MAX_LEVEL, "stop level");
	} else if (streq(cmd, "stop-depth") || streq(cmd, "depth")) {
		require_args(argc, 2, cmd); opt_stop_depth = (int)parse_long(argv[1], 0, 32767, "stop depth");
	} else if (streq(cmd, "start-depth")) {
		require_args(argc, 2, "start-depth"); opt_start_depth = (int)parse_long(argv[1], 1, 999, "start depth");
	} else if (streq(cmd, "start-build")) {
		require_args(argc, 2, "start-build"); set_path(&opt_start_build, argv[1], true);
	} else if (streq(cmd, "start-monsters")) {
		require_args(argc, 2, "start-monsters"); set_path(&opt_start_monsters, argv[1], false);
	} else if (streq(cmd, "option")) {
		require_args(argc, 3, "option"); add_option(argv[1], parse_bool(argv[2]));
	} else if (streq(cmd, "borg-init-draw")) {
		require_args(argc, 2, "borg-init-draw"); opt_borg_init_draw = parse_bool(argv[1]);
	} else if (streq(cmd, "world-root")) {
		require_args(argc, 2, "world-root"); set_path(&opt_world_root, argv[1], true);
	} else if (streq(cmd, "name")) {
		require_args(argc, 2, "name");
		if (strlen(argv[1]) >= sizeof(arg_name)) oracle_fail("player name too long");
		my_strcpy(arg_name, argv[1], sizeof(arg_name));
	} else {
		oracle_fail("%s:%d: unknown case directive '%s'", source, line_number, cmd);
	}
}

static void load_case(const char *path)
{
	FILE *fp = fopen(path, "rb");
	char buf[4096];
	char *slash;
	int line = 0;
	bool commands = false;
	size_t capacity = 0;
	if (!fp) oracle_fail("cannot open case file %s", path);
	case_directory = string_make(path);
	slash = strrchr(case_directory, '/');
	if (slash) *slash = '\0'; else my_strcpy(case_directory, ".", strlen(case_directory) + 1);
	while (fgets(buf, sizeof(buf), fp)) {
		size_t len = strlen(buf);
		line++;
		if (!strchr(buf, '\n') && !feof(fp)) oracle_fail("%s:%d: case line too long", path, line);
		if (len && buf[len - 1] == '\n') buf[--len] = '\0';
		if (len && buf[len - 1] == '\r') oracle_fail("%s:%d: CR line endings are not accepted", path, line);
		if (!commands && streq(buf, "--")) {
			commands = true;
			case_has_command_section = true;
			continue;
		}
		if (commands) {
			if (script_count == ORACLE_SCRIPT_MAX) oracle_fail("too many case script lines");
			script_lines = grow_array(script_lines, &capacity, sizeof(*script_lines), script_count);
			script_lines[script_count].text = string_make(buf);
			script_lines[script_count].line = line;
			script_count++;
		} else {
			case_directive(buf, path, line);
		}
	}
	if (ferror(fp) || fclose(fp)) oracle_fail("cannot read case file %s", path);
}

const char help_oracle[] = "Deterministic no-display oracle; subopts --output DIR --seed N [--case FILE | --keys FILE]";

errr init_oracle(int argc, char *argv[])
{
	const char *env;
	int i;
	/* Find the output first so every later diagnosed failure has a summary. */
	for (i = 1; i < argc; i++) if (streq(argv[i], "--output") || streq(argv[i], "-output")) {
		if (++i == argc) { fprintf(stderr, "oracle: missing --output value\n"); return 1; }
		opt_output = argv[i];
	}
	if (!opt_output) {
		fprintf(stderr, "oracle: --output DIR is required\n");
		return 1;
	}
	if (!dir_exists(opt_output) && !dir_create(opt_output)) {
		fprintf(stderr, "oracle: cannot create output directory %s\n", opt_output);
		return 1;
	}
	/* Never read preferences or collide with saves in the shared build/user
	 * directories.  Each run's mutable paths live beneath its own output. */
	isolate_output_path(&ANGBAND_DIR_USER, "user");
	isolate_output_path(&ANGBAND_DIR_SAVE, "save");
	isolate_output_path(&ANGBAND_DIR_PANIC, "panic");
	isolate_output_path(&ANGBAND_DIR_SCORES, "scores");
	isolate_output_path(&ANGBAND_DIR_ARCHIVE, "archive");
	keylog_fp = output_file("keys.log", false);
	msglog_fp = output_file("messages.log", false);
	statelog_fp = output_file("state.log", false);
	commands_fp = output_file("commands.log", false);
	if (!getenv("ANGBAND_TRACE_DIR") && setenv("ANGBAND_TRACE_DIR", opt_output, 0) != 0)
		oracle_fail("cannot set ANGBAND_TRACE_DIR");
#ifdef ANGBAND_TRACE
	/* A selected trace has an output file even if the case quits before the
	 * first observation.  The trace implementation later opens it normally. */
	{
		const char *dir = getenv("ANGBAND_TRACE_DIR");
		if (dir && *dir) {
			char path[1024];
			FILE *fp;
			path_build(path, sizeof(path), dir, "trace.log");
			fp = fopen(path, "wb");
			if (!fp) oracle_fail("cannot create %s", path);
			if (fclose(fp)) oracle_fail("cannot close %s", path);
		}
	}
#endif

	/* A case supplies defaults; later command-line options override them. */
	for (i = 1; i < argc; i++) if (streq(argv[i], "--case") || streq(argv[i], "-case")) {
		if (++i == argc) oracle_fail("missing case filename");
		if (opt_case) oracle_fail("duplicate --case");
		opt_case = argv[i];
		load_case(opt_case);
	}
	env = getenv("ANGBAND_SEED");
	if (!seed_seen && env && *env) parse_seed(env);
	for (i = 1; i < argc; i++) {
		const char *arg = argv[i];
		if (streq(arg, "--case") || streq(arg, "-case")) { i++; continue; }
		if (streq(arg, "--output") || streq(arg, "-output")) { i++; continue; }
		if (streq(arg, "--seed") || streq(arg, "-seed")) {
			if (++i == argc) oracle_fail("missing seed");
			parse_seed(argv[i]);
		} else if (streq(arg, "--keys") || streq(arg, "-keys")) {
			if (++i == argc) oracle_fail("missing keys.log filename");
			set_path(&opt_keys, argv[i], false);
		} else if (streq(arg, "--script") || streq(arg, "-script")) {
			if (++i == argc) oracle_fail("missing command script");
			set_path(&opt_script, argv[i], false);
		} else if (streq(arg, "--race") || streq(arg, "-race") || streq(arg, "--class") || streq(arg, "-class")) {
			char *end;
			long index;
			bool race = strstr(arg, "race") != NULL;
			if (++i == argc) oracle_fail("missing %s", arg);
			index = strtol(argv[i], &end, 10);
			if (*argv[i] && !*end) {
				if (index < 0 || index > 25) oracle_fail("birth index out of range");
				if (race) { opt_race = (int)index; opt_race_name = NULL; }
				else { opt_class = (int)index; opt_class_name = NULL; }
			} else if (race) set_path(&opt_race_name, argv[i], false);
			else set_path(&opt_class_name, argv[i], false);
		} else if (streq(arg, "--turns") || streq(arg, "-turns")) {
			if (++i == argc) oracle_fail("missing turn cap");
			opt_turns = parse_long(argv[i], 0, LONG_MAX, "turn cap");
		} else if (streq(arg, "--exact-turns") || streq(arg, "-exact-turns")) {
			opt_exact_turns = true;
		} else if (streq(arg, "--stop-level") || streq(arg, "-stop-level") || streq(arg, "--clev") || streq(arg, "-clev")) {
			if (++i == argc) oracle_fail("missing stop level");
			opt_stop_level = (int)parse_long(argv[i], 0, PY_MAX_LEVEL, "stop level");
		} else if (streq(arg, "--stop-depth") || streq(arg, "-stop-depth") || streq(arg, "--depth") || streq(arg, "-depth")) {
			if (++i == argc) oracle_fail("missing stop depth");
			opt_stop_depth = (int)parse_long(argv[i], 0, 32767, "stop depth");
		} else if (streq(arg, "--start-depth") || streq(arg, "-start-depth")) {
			if (++i == argc) oracle_fail("missing start depth");
			opt_start_depth = (int)parse_long(argv[i], 1, 999, "start depth");
		} else if (streq(arg, "--start-build") || streq(arg, "-start-build")) {
			if (++i == argc) oracle_fail("missing start build");
			set_path(&opt_start_build, argv[i], false);
		} else if (streq(arg, "--start-monsters") || streq(arg, "-start-monsters")) {
			if (++i == argc) oracle_fail("missing start monsters");
			set_path(&opt_start_monsters, argv[i], false);
		} else if (streq(arg, "--option") || streq(arg, "-option")) {
			if (++i == argc) oracle_fail("missing option");
			if (strchr(argv[i], '=')) option_argument(argv[i]);
			else {
				const char *name = argv[i];
				if (++i == argc) oracle_fail("missing option value");
				add_option(name, parse_bool(argv[i]));
			}
		} else if (streq(arg, "--no-borg-init-draw")) {
			opt_borg_init_draw = false;
		} else if (streq(arg, "--borg-init-draw")) {
			if (++i == argc) oracle_fail("missing borg-init-draw boolean");
			opt_borg_init_draw = parse_bool(argv[i]);
		} else if (streq(arg, "--world-root") || streq(arg, "-world-root")) {
			if (++i == argc) oracle_fail("missing world root");
			set_path(&opt_world_root, argv[i], false);
		} else if (streq(arg, "--name") || streq(arg, "-name")) {
			if (++i == argc) oracle_fail("missing player name");
			if (strlen(argv[i]) >= sizeof(arg_name)) oracle_fail("player name too long");
			my_strcpy(arg_name, argv[i], sizeof(arg_name));
		} else {
			oracle_fail("bad argument '%s'", arg);
		}
	}
	if (!seed_seen) oracle_fail("a seed is required (--seed N or ANGBAND_SEED)");
	if (opt_exact_turns && opt_turns <= 0) oracle_fail("exact-turns requires a positive turn cap");
	if (opt_start_build && !opt_start_depth) oracle_fail("start-build requires start-depth");
	if (opt_start_monsters && !opt_start_depth) oracle_fail("start-monsters requires start-depth");
	if (!opt_keys && (opt_start_depth || opt_start_build || opt_start_monsters))
		oracle_fail("synthetic start options require --keys or a case keys directive");
	if (opt_script && script_count) oracle_fail("case inline commands conflict with --script");
	if (opt_script) load_script_path(opt_script);
	else if (!script_count && !opt_keys && (!opt_case || !case_has_command_section))
		load_script_stream(stdin, "<stdin>");
	if (opt_keys) load_replay(opt_keys);
	scan_init_boundary_requests();
	savefile[0] = '\0';
	if (arg_name[0] && savefile_name_already_used(arg_name, true, true))
		oracle_fail("output directory already contains a save for '%s'; use a fresh run directory", arg_name);

	if (opt_keys) {
		/* This is main-borgh.c's explicit, point-based birth prefix.  Race and
		 * class markers become that menu's all_letters_nohjkl selection once the
		 * data tables exist.  No Borg start keys (Ctrl-Z, z) are appended. */
		auto_add(ESCAPE);                  /* pause_line() splash */
		auto_add(ORACLE_AUTO_RACE);
		auto_add(KC_ENTER);                /* race */
		auto_add(ORACLE_AUTO_CLASS);
		auto_add(KC_ENTER);                /* class */
		auto_add(KC_ENTER);                /* point based */
		auto_add(KC_ENTER);                /* accept points */
		auto_add(KC_ENTER);                /* default name */
		auto_add('y');                     /* accept history */
		auto_add(KC_ENTER);                /* final confirm */
		auto_add(ORACLE_AUTO_START);
	}

	borgh_key_hook = oracle_key;
	borgh_message_hook = oracle_message;
	borgh_turn_hook = oracle_tick;
	borgh_command_hook = NULL;
	term_data_link(0);
	return 0;
}

#endif /* USE_ORACLE && BORG_HARNESS */
