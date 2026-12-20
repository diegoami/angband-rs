/* Data-layer vector capture (T3.1). All results come from the pinned C. */
#include "vec_data.h"

#include "datafile.h"
#include "parser.h"
#include "randname.h"
#include "z-virt.h"

#include <inttypes.h>
#include <stdio.h>
#include <string.h>

struct vector {
	FILE *file;
	size_t cases;
};

static void json_string(FILE *file, const char *text)
{
	const unsigned char *p = (const unsigned char *)text;

	if (!p) {
		fputs("null", file);
		return;
	}
	fputc('"', file);
	for (; *p; p++) {
		if (*p == '"' || *p == '\\') fputc('\\', file);
		if (*p < 0x20) fprintf(file, "\\u%04x", (unsigned)*p);
		else fputc(*p, file);
	}
	fputc('"', file);
}

static void case_start(struct vector *v, const char *name)
{
	if (v->cases++) fputs(",\n", v->file);
	fputs("    {\n      \"name\": ", v->file);
	json_string(v->file, name);
}

static void field(struct vector *v, const char *key)
{
	fprintf(v->file, ",\n      \"%s\": ", key);
}

static void field_string(struct vector *v, const char *key, const char *value)
{
	field(v, key);
	json_string(v->file, value);
}

static void field_number(struct vector *v, const char *key, int64_t value)
{
	field(v, key);
	fprintf(v->file, "%" PRId64, value);
}

static void field_random(struct vector *v, const char *key, random_value value)
{
	field(v, key);
	fprintf(v->file, "{\"base\": %d, \"dice\": %d, \"sides\": %d, \"m_bonus\": %d}",
		value.base, value.dice, value.sides, value.m_bonus);
}

static void case_end(struct vector *v)
{
	fputs("\n    }", v->file);
}

/* Use the same key/value provenance as the z vectors. */
static bool write_build_id(FILE *file, FILE *identity)
{
	char line[1024];
	size_t count = 0;

	while (fgets(line, sizeof(line), identity)) {
		char *equal = strchr(line, '=');
		if (!equal || (!strchr(line, '\n') && !feof(identity))) return false;
		line[strcspn(line, "\r\n")] = '\0';
		*equal++ = '\0';
		fprintf(file, "%s\n    ", count++ ? "," : "");
		json_string(file, line);
		fputs(": ", file);
		json_string(file, equal);
	}
	return count && !ferror(identity);
}

/* randname.c:randname_make:77-158, using the loaded names.txt sections. */
static bool capture_randname(struct vector *v)
{
	static const struct {
		const char *label;
		uint32_t seed;
		size_t count, min, max;
	} cases[] = {
		{ "one", 1, 1, 4, 8 },
		{ "four", 305419896, 4, 5, 9 },
		{ "twelve", 4294967295U, 12, 6, 12 },
	};
	static const char *const sections[] = { NULL, "tolkien", "scroll" };
	const bool saved_quick = Rand_quick;
	const uint32_t saved_value = Rand_value;
	int section;
	size_t i;

	if (!name_sections) return false;
	for (section = RANDNAME_TOLKIEN; section < RANDNAME_NUM_TYPES; section++) {
		if (!name_sections[section]) return false;
	}

	Rand_quick = true;
	for (section = RANDNAME_TOLKIEN; section < RANDNAME_NUM_TYPES; section++) {
		for (i = 0; i < N_ELEMENTS(cases); i++) {
			char label[32];
			size_t j;

			Rand_value = cases[i].seed;
			snprintf(label, sizeof(label), "%s-%s", sections[section], cases[i].label);
			case_start(v, label);
			field_number(v, "section", section);
			field_string(v, "rng_mode", "quick");
			field_number(v, "seed", cases[i].seed);
			field_number(v, "count", cases[i].count);
			field_number(v, "min", cases[i].min);
			field_number(v, "max", cases[i].max);
			field(v, "names");
			fputc('[', v->file);
			for (j = 0; j < cases[i].count; j++) {
				char name[16];
				size_t length = randname_make((randname_type)section,
					cases[i].min, cases[i].max, name, sizeof(name), name_sections);
				if (j) fputs(", ", v->file);
				fputs("{\"text\": ", v->file);
				json_string(v->file, name);
				fprintf(v->file, ", \"length\": %zu}", length);
			}
			fputc(']', v->file);
			field_number(v, "final_rand_value", Rand_value);
			case_end(v);
		}
	}
	/* In quick mode, Rand_div advances Rand_value only. */
	Rand_value = saved_value;
	Rand_quick = saved_quick;
	return true;
}

static enum parser_error record_values(struct parser *p)
{
	struct vector *v = parser_priv(p);
	field_number(v, "signed", parser_getint(p, "signed"));
	field_number(v, "unsigned", parser_getuint(p, "unsigned"));
	field_string(v, "symbol", parser_getsym(p, "symbol"));
	field_random(v, "roll", parser_getrand(p, "roll"));
	field_number(v, "glyph", parser_getchar(p, "glyph"));
	field_string(v, "text", parser_hasval(p, "text") ? parser_getstr(p, "text") : NULL);
	return PARSE_ERROR_NONE;
}

/* parser.c:parser_parse:221-364 and datafile.c:parser_error_str:34-38. */
static bool capture_parser(struct vector *v)
{
	static const char *const error_names[] = {
#define PARSE_ERROR(name, message) #name,
#include "list-parser-errors.h"
#undef PARSE_ERROR
	};
	static const struct {
		const char *name, *line;
	} cases[] = {
		{ "all-types", "values:-12:0x2a:dagger:2+3d4M5:Ω:label:with:colons" },
		{ "optional-omitted", "values:0x10tail:077:key:5:$" },
		{ "colon-character", "values:0:1:key:5:::after colon" },
		{ "unknown-directive", "unknown:1" },
		{ "comment-after-error", "  # ignored" },
		{ "blank-line", " \t" },
		{ "missing-character", "values:1:2:key:5" },
		{ "invalid-signed", "values:no-int:2:key:5:A" },
		{ "negative-unsigned", "values:1:-2:key:5:A" },
		{ "invalid-random", "values:1:2:key:no-dice:A" },
		{ "character-too-long", "values:1:2:key:5:AB" },
	};
	const char *spec = "values int signed uint unsigned sym symbol rand roll char glyph ?str text";
	struct parser *p = parser_new();
	size_t i;

	if (parser_reg(p, spec, record_values)) {
		parser_destroy(p);
		return false;
	}
	parser_setpriv(p, v);
	for (i = 0; i < N_ELEMENTS(cases); i++) {
		struct parser_state state;
		enum parser_error result;

		case_start(v, cases[i].name);
		field_string(v, "spec", spec);
		field_string(v, "line_text", cases[i].line);
		result = parser_parse(p, cases[i].line);
		parser_getstate(p, &state);
		field_number(v, "result", result);
		field_number(v, "state_error", state.error);
		field_number(v, "line", state.line);
		field_number(v, "column", state.col);
		field_string(v, "detail", state.msg);
		case_end(v);
	}
	parser_destroy(p);

	for (i = 0; i < N_ELEMENTS(error_names); i++) {
		case_start(v, error_names[i]);
		field_number(v, "error_code", i);
		field_string(v, "message", parser_error_str[i]);
		case_end(v);
	}
	return true;
}

enum helper {
	GRAB_RANDOM, GRAB_INTEGER, GRAB_RANGE, GRAB_INDEX, GRAB_BASE, GRAB_NAME, FLAGS
};

/* datafile.c:lookup_flag:149-159 and the grab/remove helpers at 245-473. */
static bool capture_datafile(struct vector *v)
{
	static const char *const helpers[] = {
		"grab_rand_value", "grab_int_value", "grab_int_range", "grab_index_and_int",
		"grab_base_and_int", "grab_name", "lookup_grab_remove_flag",
	};
	static const struct {
		enum helper helper;
		const char *name, *input, *argument;
	} cases[] = {
		{ GRAB_RANDOM, "random-value", "FIRE[2+3d4M5]", NULL },
		{ GRAB_RANDOM, "invalid-random-value", "FIRE[bad dice]", NULL },
		{ GRAB_RANDOM, "unknown-random-name", "LIGHT[2d4]", NULL },
		{ GRAB_INTEGER, "integer-value", "COLD[-7]", NULL },
		{ GRAB_INTEGER, "unknown-integer-name", "LIGHT[3]", NULL },
		{ GRAB_INTEGER, "integer-trailing-bracket-text", "COLD[7]suffix", NULL },
		{ GRAB_INTEGER, "missing-bracket", "FIRE[2", NULL },
		{ GRAB_INTEGER, "overflow", "FIRE[99999999999999999999]", NULL },
		{ GRAB_RANGE, "whitespace-range", "-3 \t9", NULL },
		{ GRAB_RANGE, "word-range", "-3 to 9", "to" },
		{ GRAB_RANGE, "backwards-range", "9 to -3", "to" },
		{ GRAB_RANGE, "unexpected-separator", "-3 Xto 9", "to" },
		{ GRAB_RANGE, "trailing-range-text", "-3 to 9 x", "to" },
		{ GRAB_INDEX, "prefixed-index", "RES_COLD[25]", "RES_" },
		{ GRAB_INDEX, "unknown-index", "RES_LIGHT[25]", "RES_" },
		{ GRAB_BASE, "monster-base", "SLAY_orc[3]", NULL },
		{ GRAB_BASE, "wrong-slay-prefix", "BRAND_orc[3]", NULL },
		{ GRAB_NAME, "match-name", "COLD", "element" },
		{ FLAGS, "first-flag", "FIRE", NULL },
		{ FLAGS, "second-flag", "COLD", NULL },
		{ FLAGS, "unknown-flag", "fire", NULL },
	};
	const char *types[] = { "FIRE", "COLD", NULL };
	const char *flags[] = { NULL, "FIRE", "COLD", NULL };
	size_t i;

	for (i = 0; i < N_ELEMENTS(cases); i++) {
		const char *input = cases[i].input;
		const char *argument = cases[i].argument;
		int value = 111, index = 222;
		random_value rolls[] = { { 1, 2, 3, 4 }, { 5, 6, 7, 8 } };
		int numbers[] = { 11, 22 };
		char *base = NULL;
		bitflag bits[FLAG_SIZE(2)] = { 0 };
		errr result;

		case_start(v, cases[i].name);
		field_string(v, "helper", helpers[cases[i].helper]);
		field_string(v, "input", input);
		if (argument) field_string(v, "argument", argument);

		switch (cases[i].helper) {
		case GRAB_RANDOM:
			result = grab_rand_value(rolls, types, input);
			field_random(v, "fire", rolls[0]);
			field_random(v, "cold", rolls[1]);
			break;
		case GRAB_INTEGER:
			result = grab_int_value(numbers, types, input);
			field_number(v, "fire", numbers[0]);
			field_number(v, "cold", numbers[1]);
			break;
		case GRAB_RANGE:
			result = grab_int_range(&value, &index, input, argument);
			field_number(v, "lo", value);
			field_number(v, "hi", index);
			break;
		case GRAB_INDEX:
			result = grab_index_and_int(&value, &index, types, argument, input);
			field_number(v, "value", value);
			field_number(v, "index", index);
			break;
		case GRAB_BASE:
			result = grab_base_and_int(&value, &base, input);
			field_number(v, "value", value);
			field_string(v, "base", base);
			string_free(base);
			break;
		case GRAB_NAME:
			result = grab_name(argument, input, types, 2, &index);
			field_number(v, "index", index);
			break;
		case FLAGS:
			field_number(v, "index", lookup_flag(flags, input));
			result = grab_flag(bits, N_ELEMENTS(bits), flags, input);
			field_number(v, "after_grab", bits[0]);
			field_number(v, "remove_result", remove_flag(bits, N_ELEMENTS(bits), flags, input));
			field_number(v, "after_remove", bits[0]);
			break;
		default:
			return false;
		}
		field_number(v, "result", result);
		case_end(v);
	}
	return true;
}

typedef bool (*capture_fn)(struct vector *);

static capture_fn find_capture(const char *command)
{
	if (strcmp(command, "vec-randname") == 0) return capture_randname;
	if (strcmp(command, "vec-parser") == 0) return capture_parser;
	if (strcmp(command, "vec-datafile") == 0) return capture_datafile;
	return NULL;
}

bool oracle_vec_data_supported(const char *command)
{
	return find_capture(command) != NULL;
}

bool oracle_vec_data(const char *command, const char *output_directory)
{
	char path[1024], identity_path[1024];
	FILE *identity;
	struct vector v = { 0 };
	capture_fn capture = find_capture(command);
	bool okay;

	if (!capture) return false;
	if (snprintf(path, sizeof(path), "%s/%s.json", output_directory, command)
		>= (int)sizeof(path)) return false;
	if (snprintf(identity_path, sizeof(identity_path), "%s/BUILD_ID", output_directory)
		>= (int)sizeof(identity_path)) return false;
	identity = fopen(identity_path, "r");
	if (!identity) return false;
	v.file = fopen(path, "wbx");
	if (!v.file) {
		fclose(identity);
		return false;
	}
	fputs("{\n  \"format\": \"angband-rs/vector@1\",\n  \"name\": ", v.file);
	json_string(v.file, command);
	fputs(",\n  \"build\": {", v.file);
	okay = write_build_id(v.file, identity);
	if (fclose(identity)) okay = false;
	if (okay) {
		fputs("\n  },\n  \"cases\": [\n", v.file);
		okay = capture(&v);
		fputs("\n  ]\n}\n", v.file);
	}
	if (ferror(v.file)) okay = false;
	if (fclose(v.file)) okay = false;
	if (!okay) remove(path);
	return okay;
}
