/* Deterministic Z-layer vector capture (T1.6). No game rule is implemented here. */
#include "vec_z.h"

#include "game-world.h"
#include "main-borgh.h"
#include "message.h"
#include "z-bitflag.h"
#include "z-color.h"
#include "z-dice.h"
#include "z-expression.h"
#include "z-form.h"
#include "z-quark.h"
#include "z-queue.h"
#include "z-rand.h"
#include "z-textblock.h"
#include "z-util.h"
#include "z-virt.h"

#include <inttypes.h>
#include <limits.h>
#include <locale.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct vector {
	FILE *file;
	int cases;
};

static void json_string(FILE *file, const char *text)
{
	const unsigned char *p = (const unsigned char *)text;
	if (!text) { fputs("null", file); return; }
	fputc('"', file);
	while (*p) {
		switch (*p) {
			case '"': fputs("\\\"", file); break;
			case '\\': fputs("\\\\", file); break;
			case '\b': fputs("\\b", file); break;
			case '\f': fputs("\\f", file); break;
			case '\n': fputs("\\n", file); break;
			case '\r': fputs("\\r", file); break;
			case '\t': fputs("\\t", file); break;
			default:
				if (*p < 0x20) fprintf(file, "\\u%04x", *p);
				else fputc(*p, file);
		}
		p++;
	}
	fputc('"', file);
}

static void case_start(struct vector *v, const char *name)
{
	if (v->cases++) fputs(",\n", v->file);
	fputs("    {\n      \"name\": ", v->file);
	json_string(v->file, name);
}

static void field_start(struct vector *v, const char *key)
{
	fputs(",\n      ", v->file);
	json_string(v->file, key);
	fputs(": ", v->file);
}

static void field_string(struct vector *v, const char *key, const char *value)
{
	field_start(v, key); json_string(v->file, value);
}

static void field_int(struct vector *v, const char *key, int64_t value)
{
	field_start(v, key); fprintf(v->file, "%" PRId64, value);
}

static void field_uint(struct vector *v, const char *key, uint64_t value)
{
	field_start(v, key); fprintf(v->file, "%" PRIu64, value);
}

static void field_bool(struct vector *v, const char *key, bool value)
{
	field_start(v, key); fputs(value ? "true" : "false", v->file);
}

static void field_hex(struct vector *v, const char *key, const void *data, size_t size)
{
	const uint8_t *bytes = data;
	size_t i;
	field_start(v, key);
	fputc('"', v->file);
	for (i = 0; i < size; i++) fprintf(v->file, "%02x", bytes[i]);
	fputc('"', v->file);
}

static void field_i32_array(struct vector *v, const char *key,
	const int32_t *values, size_t count)
{
	size_t i;
	field_start(v, key); fputc('[', v->file);
	for (i = 0; i < count; i++) fprintf(v->file, "%s%" PRId32, i ? ", " : "", values[i]);
	fputc(']', v->file);
}

static void field_int_array(struct vector *v, const char *key,
	const int *values, size_t count)
{
	size_t i;
	field_start(v, key); fputc('[', v->file);
	for (i = 0; i < count; i++) fprintf(v->file, "%s%d", i ? ", " : "", values[i]);
	fputc(']', v->file);
}

static void field_uint_array(struct vector *v, const char *key,
	const uint32_t *values, size_t count)
{
	size_t i;
	field_start(v, key); fputc('[', v->file);
	for (i = 0; i < count; i++) fprintf(v->file, "%s%" PRIu32, i ? ", " : "", values[i]);
	fputc(']', v->file);
}

static void field_size_array(struct vector *v, const char *key,
	const size_t *values, size_t count)
{
	size_t i;
	field_start(v, key); fputc('[', v->file);
	for (i = 0; i < count; i++) fprintf(v->file, "%s%zu", i ? ", " : "", values[i]);
	fputc(']', v->file);
}

static void field_u8_array(struct vector *v, const char *key,
	const uint8_t *values, size_t count)
{
	size_t i;
	field_start(v, key); fputc('[', v->file);
	for (i = 0; i < count; i++) fprintf(v->file, "%s%u", i ? ", " : "", values[i]);
	fputc(']', v->file);
}

static void field_string_array(struct vector *v, const char *key,
	const char *const *values, size_t count)
{
	size_t i;
	field_start(v, key); fputc('[', v->file);
	for (i = 0; i < count; i++) {
		if (i) fputs(", ", v->file);
		json_string(v->file, values[i]);
	}
	fputc(']', v->file);
}

static void case_end(struct vector *v)
{
	fputs("\n    }", v->file);
}

static bool vector_open(struct vector *v, const char *command, const char *directory)
{
	char path[1024], line[1024];
	FILE *identity;
	int count = 0;

	if (snprintf(path, sizeof(path), "%s/%s.json", directory, command + 4) >=
		(int)sizeof(path)) return false;
	v->file = fopen(path, "wbx");
	if (!v->file) return false;
	v->cases = 0;
	fputs("{\n  \"format\": \"angband-rs/vector@1\",\n  \"name\": ", v->file);
	json_string(v->file, command);
	fputs(",\n  \"build\": {", v->file);
	if (snprintf(path, sizeof(path), "%s/BUILD_ID", directory) >= (int)sizeof(path))
		return false;
	identity = fopen(path, "r");
	if (!identity) return false;
	while (fgets(line, sizeof(line), identity)) {
		char *equal = strchr(line, '=');
		char *end = line + strlen(line);
		while (end > line && (end[-1] == '\n' || end[-1] == '\r')) *--end = '\0';
		if (!equal) { fclose(identity); return false; }
		*equal++ = '\0';
		fprintf(v->file, "%s\n    ", count++ ? "," : "");
		json_string(v->file, line);
		fputs(": ", v->file);
		json_string(v->file, equal);
	}
	if (ferror(identity) || fclose(identity)) return false;
	if (!count) return false;
	fputs("\n  },\n  \"cases\": [\n", v->file);
	return true;
}

static bool vector_close(struct vector *v)
{
	fputs("\n  ]\n}\n", v->file);
	if (ferror(v->file)) { fclose(v->file); return false; }
	return fclose(v->file) == 0;
}

static void hash_u32(uint64_t *hash, uint32_t value)
{
	int i;
	for (i = 0; i < 4; i++) {
		*hash ^= (value >> (8 * i)) & 0xff;
		*hash *= 1099511628211ULL;
	}
}

static void hash_string(char *out, uint64_t hash)
{
	snprintf(out, 17, "%016" PRIx64, hash);
}

static const char *const rng_rotation[] = {
	"Rand_div(1000)", "randint0(100)", "randint1(100)",
	"rand_range(-50,50)", "rand_spread(20,10)", "one_in_(17)",
	"damroll(3,6)", "damcalc(3,6,aspect)", "m_bonus(20,level)",
	"m_bonus_calc(20,level,aspect)", "Rand_normal(100,20)",
	"Rand_sample(50,100,-50,20,30)", "random_chance_check(percent/10)",
	"random_chance_scaled(percent/10,1000)", "randcalc({2,3,6,4},level,aspect)",
	"randcalc_valid | randcalc_varies<<1"
};

static void capture_rng_mode(struct vector *v, bool quick, uint32_t seed)
{
	static const char *const aspect_names[] = {
		"MINIMISE", "AVERAGE", "MAXIMISE", "EXTREMIFY", "RANDOMISE"
	};
	uint64_t hash = 14695981039346656037ULL, state_hash = 14695981039346656037ULL;
	int32_t first[8] = { 0 }, last[8] = { 0 };
	char name[80], digest[17], state_digest[17];
	uint32_t i;
	int j;

	Rand_quick = quick;
	Rand_value = seed;
	state_i = 0;
	Rand_state_init(seed);
	for (i = 0; i < 100000; i++) {
		random_chance chance = { (int32_t)((i / 16) % 11), 10 };
		random_value value = { 2, 3, 6, 4 };
		int level = (int)((i / 16) % 140);
		aspect asp = (aspect)((i / 16) % 5);
		int32_t result;
		switch (i % 16) {
			case 0: result = (int32_t)Rand_div(1000); break;
			case 1: result = randint0(100); break;
			case 2: result = randint1(100); break;
			case 3: result = rand_range(-50, 50); break;
			case 4: result = rand_spread(20, 10); break;
			case 5: result = one_in_(17); break;
			case 6: result = damroll(3, 6); break;
			case 7: result = damcalc(3, 6, asp); break;
			case 8: result = m_bonus(20, level); break;
			case 9: result = m_bonus_calc(20, level, asp); break;
			case 10: result = Rand_normal(100, 20); break;
			case 11: result = Rand_sample(50, 100, -50, 20, 30); break;
			case 12: result = random_chance_check(chance); break;
			case 13: result = random_chance_scaled(chance, 1000); break;
			case 14: result = randcalc(value, level, asp); break;
			default:
			{
				int32_t minimum = randcalc(value, level, MINIMISE);
				result = (randcalc_valid(value, minimum) ? 1 : 0) |
					(randcalc_varies(value) ? 2 : 0);
				break;
			}
		}
		if (i < 8) first[i] = result;
		if (i >= 100000 - 8) last[i - (100000 - 8)] = result;
		hash_u32(&hash, (uint32_t)result);
	}
	for (j = 0; j < RAND_DEG; j++) hash_u32(&state_hash, STATE[j]);
	hash_string(digest, hash);
	hash_string(state_digest, state_hash);
	snprintf(name, sizeof(name), "%s-seed-%" PRIu32, quick ? "quick" : "well", seed);
	case_start(v, name);
	field_string(v, "generator", quick ? "quick" : "WELL1024a");
	field_uint(v, "seed", seed);
	field_uint(v, "draws", 100000);
	field_string_array(v, "rotation", rng_rotation, N_ELEMENTS(rng_rotation));
	field_string_array(v, "aspect_order", aspect_names, N_ELEMENTS(aspect_names));
	field_i32_array(v, "first", first, 8);
	field_i32_array(v, "last", last, 8);
	field_string(v, "digest_fnv1a64_le_u32", digest);
	field_uint(v, "Rand_value", Rand_value);
	field_uint(v, "state_i", state_i);
	field_string(v, "STATE_fnv1a64_le_u32", state_digest);
	case_end(v);
}

static void capture_rng(struct vector *v)
{
	static const uint32_t seeds[] = { 0, 1, 305419896, UINT32_MAX };
	static const uint32_t simple_bounds[] = { 1, 2, 17, 1000000 };
	uint64_t hash = 14695981039346656037ULL;
	int32_t first[8] = { 0 }, last[8] = { 0 };
	char digest[17];
	uint32_t i;
	size_t j;
	for (j = 0; j < 2; j++)
		for (i = 0; i < N_ELEMENTS(seeds); i++) capture_rng_mode(v, j == 0, seeds[i]);
	for (i = 0; i < 1000; i++) {
		uint32_t bound = simple_bounds[i % N_ELEMENTS(simple_bounds)];
		uint32_t result = Rand_simple(bound);
		if (i < 8) first[i] = (int32_t)result;
		if (i >= 992) last[i - 992] = (int32_t)result;
		hash_u32(&hash, bound);
		hash_u32(&hash, result);
	}
	hash_string(digest, hash);
	case_start(v, "simple-fixed-time-and-pid");
	field_uint(v, "draws", 1000);
	field_uint(v, "time_equivalent", 0);
	field_uint(v, "pid_equivalent", 1);
	field_uint_array(v, "bounds", simple_bounds, N_ELEMENTS(simple_bounds));
	field_i32_array(v, "first", first, 8);
	field_i32_array(v, "last", last, 8);
	field_string(v, "digest_fnv1a64_le_bound_result", digest);
	case_end(v);
}

static int expression_base;
static int32_t vector_expression_base(void);

static void capture_dice(struct vector *v)
{
	static const char *const inputs[] = {
		"1+2d3M4", "1+d3M4", "1+M4", "1+2d3", "1+d3", "2d3M4",
		"d3M4", "M4", "2d3", "d3", "1", "11+22d33M44", "-1+d3",
		"$A+$Bd$Cm$D", "$A+d$Cm$D", "$A+m$D", "$A+$Bd$C", "$A+d$C",
		"$Bd$Cm$D", "d$Cm$D", "m$D", "$Bd$C", "d$C", "$A",
		"$BASEd$SIDES", "d$AMm4", "$MAGE+M1", " 1 + 2 d 3 M 4 ",
		"1 1 +2d3M4", "$ BIG BASE +2d3M4", "-", "",
		"1+-2d3M4", "1+2d-3M4", "1+2d3M-4", "-$A+d3", "$base+2d3",
		"$BASE$B+2d3", "$$BASE+2d3", "$1+2d3M4", "1$+2d3M4",
		"1+$2d3M4", "1+2$d3M4", "1+2d$3M4", "1+2d3$M4", "1+2d3M$4",
		"1+2d3M4$", "1+", "1+2", "1+d", "1+2d", "1+2d3M", "+2d3"
	};
	static const char *const aspects[] = { "MINIMISE", "AVERAGE", "MAXIMISE", "EXTREMIFY", "RANDOMISE" };
	size_t i;
	for (i = 0; i < N_ELEMENTS(inputs); i++) {
		dice_t *dice = dice_new();
		random_value value = { 0, 0, 0, 0 };
		bool accepted = dice_parse_string(dice, inputs[i]);
		if (accepted) dice_random_value(dice, &value);
		case_start(v, inputs[i][0] ? inputs[i] : "<empty>");
		field_string(v, "input", inputs[i]);
		field_bool(v, "accepted", accepted);
		field_int(v, "base", value.base);
		field_int(v, "dice", value.dice);
		field_int(v, "sides", value.sides);
		field_int(v, "m_bonus", value.m_bonus);
		if (accepted && strchr(inputs[i], '$')) {
			field_bool(v, "variables_A_B_C_D",
				dice_test_variables(dice, "A", "B", "C", "D"));
		}
		dice_free(dice);
		case_end(v);
	}
	for (i = 0; i < N_ELEMENTS(aspects); i++) {
		expression_t *expression = expression_new();
		dice_t *dice = dice_new();
		random_value value = { 0, 0, 0, 0 };
		int result;
		expression_base = 3;
		expression_set_base_value(expression, vector_expression_base);
		expression_add_operations_string(expression, "* 3 - 1");
		dice_parse_string(dice, "$A + 2d3M4");
		dice_bind_expression(dice, "A", expression);
		Rand_quick = true;
		Rand_value = 12345;
		result = dice_evaluate(dice, 20, (aspect)i, &value);
		case_start(v, aspects[i]);
		field_string(v, "input", "$A + 2d3M4; A=(0*3-1)");
		field_int(v, "level", 20);
		field_string(v, "aspect", aspects[i]);
		field_int(v, "result", result);
		field_int(v, "base", value.base);
		field_int(v, "dice", value.dice);
		field_int(v, "sides", value.sides);
		field_int(v, "m_bonus", value.m_bonus);
		dice_free(dice);
		expression_free(expression);
		case_end(v);
	}
	{
		dice_t *dice = dice_new();
		random_value value = { 0, 0, 0, 0 };
		int result;
		dice_parse_string(dice, "1+2d3M4");
		Rand_quick = true;
		Rand_value = 999;
		result = dice_roll(dice, &value);
		case_start(v, "roll-fixed-quick-state");
		field_int(v, "result", result);
		field_int(v, "base", value.base);
		field_int(v, "dice", value.dice);
		field_int(v, "sides", value.sides);
		field_int(v, "m_bonus", value.m_bonus);
		dice_free(dice);
		case_end(v);
	}
}

static int32_t vector_expression_base(void) { return expression_base; }

static void capture_expression_case(struct vector *v, const char *name, int base,
	const char *const *operations, size_t count)
{
	expression_t *expression = expression_new();
	expression_t *copy;
	int32_t *results = mem_zalloc(count * sizeof(*results));
	int32_t result = 0;
	size_t i;
	bool valid = true;
	expression_base = base;
	expression_set_base_value(expression, vector_expression_base);
	for (i = 0; i < count; i++) {
		result = expression_add_operations_string(expression, operations[i]);
		results[i] = result;
		if (result < 0) valid = false;
	}
	case_start(v, name);
	field_int(v, "base", base);
	field_string_array(v, "operations", operations, count);
	field_i32_array(v, "operation_results", results, count);
	field_bool(v, "valid", valid);
	if (valid) field_int(v, "value", expression_evaluate(expression));
	copy = expression_copy(expression);
	field_bool(v, "copy_equal", expression_test_copy(expression, copy));
	expression_free(copy);
	expression_free(expression);
	mem_free(results);
	case_end(v);
}

static void capture_expr(struct vector *v)
{
	static const char *const add[] = { "+ 1 2 3" };
	static const char *const arithmetic[] = { "+ 1 2 3", "* 2", "n", "- -3", "n / 3" };
	static const char *const divide[] = { "* 4 / 3" };
	static const char *const mixed[] = { "- 1 / 5 + 3" };
	static const char *const negate[] = { "n n" };
	static const char *const multi[] = { "+ 1 -1", "+ -1 1" };
	static const char *const identity[] = { "" };
	static const char *const no_operator[] = { "44 / 3" };
	static const char *const no_operand[] = { "* + 4" };
	static const char *const bad_operator[] = { "+ 4 % 4" };
	static const char *const bad_negation[] = { "n 4 + 1" };
	static const char *const zero[] = { "/ 0" };
	static const char *const zero_many[] = { "/ 10 0" };
	static const char *const null_input[] = { NULL };
	static const char *const many[] = {
		"+ 1 2 3 4 5 6 7 8 9 0", "+ 1 2 3 4 5 6 7 8 9 0",
		"+ 1 2 3 4 5 6 7 8 9 0", "+ 1 2 3 4 5 6 7 8 9 0",
		"+ 1 2 3 4 5 6 7 8 9 0"
	};
	capture_expression_case(v, "add", 0, add, N_ELEMENTS(add));
	capture_expression_case(v, "arithmetic-and-reset-base", 9, arithmetic, N_ELEMENTS(arithmetic));
	capture_expression_case(v, "divide-truncates", 0, divide, N_ELEMENTS(divide));
	capture_expression_case(v, "mixed", 0, mixed, N_ELEMENTS(mixed));
	capture_expression_case(v, "double-negation", 7, negate, N_ELEMENTS(negate));
	capture_expression_case(v, "multiple-operands", 0, multi, N_ELEMENTS(multi));
	capture_expression_case(v, "identity", 4, identity, N_ELEMENTS(identity));
	capture_expression_case(v, "expected-operator", 0, no_operator, N_ELEMENTS(no_operator));
	capture_expression_case(v, "expected-operand", 0, no_operand, N_ELEMENTS(no_operand));
	capture_expression_case(v, "invalid-operator", 0, bad_operator, N_ELEMENTS(bad_operator));
	capture_expression_case(v, "negation-needs-operator", 0, bad_negation, N_ELEMENTS(bad_negation));
	capture_expression_case(v, "divide-zero", 0, zero, N_ELEMENTS(zero));
	capture_expression_case(v, "divide-zero-later", 0, zero_many, N_ELEMENTS(zero_many));
	capture_expression_case(v, "fifty-operations", 0, many, N_ELEMENTS(many));
	capture_expression_case(v, "null-input", 0, null_input, N_ELEMENTS(null_input));
	case_start(v, "null-expression");
	field_int(v, "result", expression_add_operations_string(NULL, "+ 1"));
	case_end(v);
}

static void capture_bitflag_case(struct vector *v, size_t size)
{
	bitflag initial[4] = { 0 }, a[4] = { 0 }, b[4] = { 0 }, other[4] = { 0 };
	char name[40];
	size_t i;
	for (i = 0; i < size; i++) { initial[i] = (uint8_t)(0xa5 + i); b[i] = (uint8_t)(0x5a + 2 * i); }
	snprintf(name, sizeof(name), "size-%zu", size);
	case_start(v, name);
	field_hex(v, "initial", initial, size);
	field_hex(v, "other", b, size);
	field_int(v, "count", flag_count(initial, size));
	field_bool(v, "empty", flag_is_empty(initial, size));
	field_bool(v, "full", flag_is_full(initial, size));
	field_bool(v, "intersects", flag_is_inter(initial, b, size));
	field_bool(v, "subset", flag_is_subset(initial, b, size));
	field_bool(v, "equal", flag_is_equal(initial, b, size));
	field_bool(v, "has-first", flag_has(initial, size, size ? FLAG_START : FLAG_END));
	field_int(v, "next-from-zero", flag_next(initial, size, 0));
	memcpy(a, initial, sizeof(a));
	if (size) {
		field_bool(v, "on-changed", flag_on(a, size, 2));
		field_bool(v, "off-changed", flag_off(a, size, 1));
	}
	field_hex(v, "on-off", a, size);
	flag_negate(a, size);
	field_hex(v, "negated", a, size);
	memcpy(a, initial, sizeof(a));
	field_bool(v, "union-changed", flag_union(a, b, size));
	field_hex(v, "union", a, size);
	memcpy(a, initial, sizeof(a));
	field_bool(v, "inter-changed", flag_inter(a, b, size));
	field_hex(v, "intersection", a, size);
	memcpy(a, initial, sizeof(a));
	field_bool(v, "diff-changed", flag_diff(a, b, size));
	field_hex(v, "difference", a, size);
	flag_copy(other, b, size);
	field_hex(v, "copy", other, size);
	flag_wipe(a, size);
	field_hex(v, "wiped", a, size);
	flag_setall(a, size);
	field_hex(v, "setall", a, size);
	flags_init(a, size, FLAG_END);
	if (size) {
		flags_set(a, size, 1, 3, FLAG_END);
		field_bool(v, "test-any", flags_test(a, size, 1, 2, FLAG_END));
		field_bool(v, "test-all", flags_test_all(a, size, 1, 3, FLAG_END));
		flags_clear(a, size, 1, FLAG_END);
		field_bool(v, "mask-changed", flags_mask(a, size, 3, FLAG_END));
	} else {
		field_bool(v, "test-any", flags_test(a, size, FLAG_END));
		field_bool(v, "test-all", flags_test_all(a, size, FLAG_END));
		field_bool(v, "mask-changed", flags_mask(a, size, FLAG_END));
	}
	field_hex(v, "varargs-final", a, size);
	case_end(v);
}

static void capture_bitflag(struct vector *v)
{
	size_t size;
	for (size = 0; size <= 3; size++) capture_bitflag_case(v, size);
}

static void capture_queue(struct vector *v)
{
	struct queue *q;
	int results[32];
	int count = 0;
	size_t i;
	q = q_new(3);
	q_push_int(q, 10); q_push_int(q, 20);
	results[count++] = (int)q_len(q);
	results[count++] = q_pop_int(q);
	q_push_int(q, 30); q_push_int(q, 40);
	while (q_len(q)) results[count++] = q_pop_int(q);
	q_free(q);
	case_start(v, "circular-wrap");
	field_int_array(v, "results", results, count);
	case_end(v);
	count = 0;
	q = q_new(3);
	q_push_int(q, 10); q_push_int(q, 20);
	results[count++] = q_pop_int(q);
	results[count++] = (int)q_resize(q, 6);
	q_push_int(q, 30); q_push_int(q, 40); q_push_int(q, 50); q_push_int(q, 60);
	results[count++] = (int)q_size(q);
	while (q_len(q)) results[count++] = q_pop_int(q);
	q_free(q);
	case_start(v, "resize-without-wrap");
	field_int_array(v, "results", results, count);
	case_end(v);
	/* Preserve the current wrapped-growth state without popping entries which
	 * q_resize() did not rebase. This is an observation, not a fix. */
	count = 0;
	q = q_new(3);
	q_push_int(q, 10); q_push_int(q, 20);
	results[count++] = q_pop_int(q);
	q_push_int(q, 30); q_push_int(q, 40);
	results[count++] = (int)q_len(q);
	results[count++] = (int)q_resize(q, 6);
	results[count++] = (int)q_len(q);
	results[count++] = (int)q_size(q);
	q_free(q);
	case_start(v, "wrapped-resize-current-c");
	field_int_array(v, "results", results, count);
	case_end(v);
	{
		static const int priorities[] = { 6, 3, 17, 16, 0, 9, -3, 14, 20, 11, 5, -4 };
		static const int payloads[] = { -3, 15, 0, -2, 8, 11, -7, 10, 1, 18, 7, 6 };
		struct priority_queue *qp = qp_new(3);
		int output[32];
		count = 0;
		output[count++] = (int)qp_size(qp);
		output[count++] = qp_resize(qp, 20, NULL);
		for (i = 0; i < N_ELEMENTS(priorities); i++) qp_push_int(qp, priorities[i], payloads[i]);
		output[count++] = (int)qp_len(qp);
		output[count++] = qp_peek_int(qp);
		output[count++] = qp_pushpop_int(qp, 100, 777);
		while (qp_len(qp)) output[count++] = qp_pop_int(qp);
		output[count++] = qp_isinvalid(qp);
		qp_free(qp, NULL);
		case_start(v, "priority-order-pushpop-and-resize");
		field_int_array(v, "priorities", priorities, N_ELEMENTS(priorities));
		field_int_array(v, "payloads", payloads, N_ELEMENTS(payloads));
		field_int_array(v, "results", output, count);
		case_end(v);
	}
}

static void capture_quark(struct vector *v)
{
	static const char *const strings[] = { "alpha", "beta", "alpha", "", "beta", "γamma" };
	uint32_t indices[N_ELEMENTS(strings)];
	size_t i;
	quarks_free();
	quarks_init();
	for (i = 0; i < N_ELEMENTS(strings); i++) indices[i] = (uint32_t)quark_add(strings[i]);
	case_start(v, "deduplicate-empty-utf8-and-growth");
	field_string_array(v, "inputs", strings, N_ELEMENTS(strings));
	field_uint_array(v, "indices", indices, N_ELEMENTS(indices));
	field_bool(v, "alpha_reused", indices[0] == indices[2]);
	field_bool(v, "beta_reused", indices[1] == indices[4]);
	for (i = 0; i < N_ELEMENTS(strings); i++) {
		char key[32];
		snprintf(key, sizeof(key), "text-%zu", i);
		field_string(v, key, quark_str(indices[i]));
	}
	case_end(v);
}

static void capture_textblock(struct vector *v)
{
	static const size_t widths[] = { 5, 10, 80 };
	textblock *left = textblock_new();
	textblock *right = textblock_new();
	const wchar_t *text;
	const uint8_t *attrs;
	int32_t codepoints[256];
	uint8_t attributes[256];
	size_t length, i;
	textblock_append(left, "Hello");
	textblock_append(left, "%d", 20);
	textblock_append_c(left, COLOUR_L_GREEN, " you");
	textblock_append_pict(left, COLOUR_L_BLUE, '<');
	textblock_append_c(right, COLOUR_L_BLUE, " Lómin");
	textblock_append_textblock(left, right);
	text = textblock_text(left);
	attrs = textblock_attrs(left);
	length = text_wcslen(text);
	if (length > 256) length = 256;
	for (i = 0; i < length; i++) { codepoints[i] = (int32_t)text[i]; attributes[i] = attrs[i]; }
	case_start(v, "append-colour-pict-copy-and-wrap");
	field_i32_array(v, "codepoints", codepoints, length);
	field_u8_array(v, "attributes", attributes, length);
	for (i = 0; i < N_ELEMENTS(widths); i++) {
		size_t *starts = NULL, *lengths = NULL;
		size_t lines = textblock_calculate_lines(left, &starts, &lengths, widths[i]);
		char key[40];
		snprintf(key, sizeof(key), "width-%zu-lines", widths[i]);
		field_uint(v, key, lines);
		snprintf(key, sizeof(key), "width-%zu-starts", widths[i]);
		field_size_array(v, key, starts, lines);
		snprintf(key, sizeof(key), "width-%zu-lengths", widths[i]);
		field_size_array(v, key, lengths, lines);
		mem_free(starts);
		mem_free(lengths);
	}
	textblock_free(right);
	textblock_free(left);
	case_end(v);
}

static void capture_form_case(struct vector *v, const char *name, const char *format_string,
	size_t max, const char *s, int number, uint32_t unsigned_number, char c)
{
	char buffer[128] = "", appended[128] = "ab";
	size_t result, end = strlen(appended);
	result = strnfmt(buffer, max, format_string, s, number, unsigned_number, c);
	strnfcat(appended, 16, &end, format_string, s, number, unsigned_number, c);
	case_start(v, name);
	field_string(v, "format", format_string);
	field_uint(v, "max", max);
	field_uint(v, "result", result);
	field_hex(v, "text_hex", buffer, strlen(buffer));
	field_uint(v, "append_end", end);
	field_hex(v, "append_text_hex", appended, strlen(appended));
	case_end(v);
}

/* T2.40 (#245): the formatter's real conversions. The value is recorded as its IEEE bits,
 * so the Rust producer feeds the formatter the identical double. */
static void capture_form_real_case(struct vector *v, const char *name, const char *format_string,
	size_t max, double value)
{
	char buffer[512] = "", appended[512] = "ab";
	size_t result, end = strlen(appended);
	uint64_t bits;
	memcpy(&bits, &value, sizeof(bits));
	result = strnfmt(buffer, max, format_string, value);
	strnfcat(appended, 32, &end, format_string, value);
	case_start(v, name);
	field_string(v, "format", format_string);
	field_uint(v, "max", max);
	field_uint(v, "value_bits", bits);
	field_uint(v, "result", result);
	field_hex(v, "text_hex", buffer, strlen(buffer));
	field_uint(v, "append_end", end);
	field_hex(v, "append_text_hex", appended, strlen(appended));
	case_end(v);
}

static void capture_form_real(struct vector *v)
{
	static const struct {
		const char *name, *format;
		size_t max;
		double value;
	} cases[] = {
		{ "f-default", "%f", 64, 1.5 },
		{ "f-negative-zero", "%f", 64, -0.0 },
		{ "f-tie-0.5", "%.0f", 64, 0.5 },
		{ "f-tie-1.5", "%.0f", 64, 1.5 },
		{ "f-tie-2.5", "%.0f", 64, 2.5 },
		{ "f-tie-3.5", "%.0f", 64, 3.5 },
		{ "f-precision-3", "%.3f", 64, 123456789.125 },
		{ "f-width-right", "%10.2f|", 64, -3.14159 },
		{ "f-width-left", "%-10.1f|", 64, 2.75 },
		{ "f-plus", "%+f", 64, 0.1 },
		{ "f-space", "% f", 64, 0.1 },
		{ "f-zero-pad", "%08.3f", 64, -1.0005 },
		{ "f-alternate", "%#.0f", 64, 3.0 },
		{ "f-twenty-digits", "%.20f", 64, 0.1 },
		{ "f-large", "%f", 64, 1e15 },
		{ "f-huge", "%f", 128, 1e22 },
		{ "f-dbl-max", "%.0f", 400, 1.7976931348623157e308 },
		{ "f-denormal", "%.30f", 64, 4.9406564584124654e-324 },
		{ "F-upper", "%F", 64, 2.5 },
		{ "e-default", "%e", 64, 123456.789 },
		{ "e-zero", "%e", 64, 0.0 },
		{ "e-precision-0", "%.0e", 64, 5.5 },
		{ "e-upper-small", "%E", 64, 1e-5 },
		{ "e-carry", "%.3e", 64, 9.9995 },
		{ "e-width", "%12.4e|", 64, -0.000123456 },
		{ "e-huge", "%e", 64, 1e100 },
		{ "e-dbl-max", "%e", 64, 1.7976931348623157e308 },
		{ "e-denormal", "%e", 64, 4.9406564584124654e-324 },
		{ "e-alternate", "%#.0e", 64, 3.0 },
		{ "g-default", "%g", 64, 100000.0 },
		{ "g-exponent-style", "%g", 64, 1000000.0 },
		{ "g-small", "%g", 64, 0.0001 },
		{ "g-smaller", "%g", 64, 0.00001 },
		{ "G-upper", "%G", 64, 1e-10 },
		{ "g-precision-3", "%.3g", 64, 1234.5 },
		{ "g-precision-10", "%.10g", 64, 0.1 },
		{ "g-alternate", "%#g", 64, 1.5 },
		{ "g-alternate-carry-tie", "%#.3g", 64, 999.5 },
		{ "g-alternate-carry", "%#.3g", 64, 999.9 },
		{ "g-alternate-carry-near", "%#.3g", 64, 999.95 },
		{ "g-alternate-carry-precision-2", "%#.2g", 64, 99.95 },
		{ "g-alternate-below-carry", "%#.3g", 64, 999.49 },
		{ "g-alternate-exact-power", "%#.3g", 64, 1000.0 },
		{ "g-alternate-small-carry", "%#.3g", 64, 0.000099999 },
		{ "G-alternate-carry-width", "%#12.3G|", 64, -999.9 },
		{ "g-carry", "%.3g", 64, 999.9 },
		{ "g-alternate-carry-default", "%#g", 64, 999999.9 },
		{ "g-alternate-carry-precision-zero", "%#.0g", 64, 9.5 },
		{ "g-alternate-already-exponent", "%#.3g", 64, 9999.5 },
		{ "g-zero", "%g", 64, 0.0 },
		{ "g-precision-0", "%.0g", 64, 0.5 },
		{ "g-width", "%10.4g|", 64, 3.14159265 },
		{ "g-huge", "%g", 64, 1e100 },
		{ "f-infinity", "%f", 64, __builtin_inf() },
		{ "e-negative-infinity", "%e", 64, -__builtin_inf() },
		{ "g-nan", "%g", 64, __builtin_nan("") },
		{ "f-infinity-width", "%10f|", 64, __builtin_inf() },
		{ "G-infinity-upper", "%G", 64, __builtin_inf() },
		{ "f-truncated", "%f", 4, 1.5 },
		{ "f-truncated-long", "%.30f", 16, 1.0 },
	};
	size_t i;
	for (i = 0; i < N_ELEMENTS(cases); i++)
		capture_form_real_case(v, cases[i].name, cases[i].format, cases[i].max, cases[i].value);
}

static void capture_form(struct vector *v)
{
	capture_form_case(v, "plain", "plain", 64, "x", 0, 0, 'c');
	/* each format takes exactly the arguments the case passes (s, number, unsigned_number, c):
	 * the first recording read one more (mixed) and the wrong one (percent), which is
	 * undefined and changed with the build (T2.40) */
	capture_form_case(v, "mixed", "%s:%d:%u:%c", 64, "x", -12, 0xbeef, 'Z');
	capture_form_case(v, "padding-precision", "[%.3s][%+06d][%08x]", 64, "truncate", 42, 0x2a, 'x');
	capture_form_case(v, "truncation", "%s:%d", 5, "abcdef", 1234, 0, 'x');
	capture_form_case(v, "one-byte", "%s", 1, "abc", 0, 0, 'x');
	capture_form_case(v, "percent", "100%% %s %d %u %c", 64, "x", 0, 0, '%');
	case_start(v, "format-resizing");
	{
		const char *text = format("%s-%08x-%d", "resize", 0x1234, -99);
		field_string(v, "text", text);
	}
	vformat_kill();
	case_end(v);
	capture_form_real(v);
}

static void capture_color(struct vector *v)
{
	static const int gammas[] = { 128, 192, 256, 300 };
	static const size_t gamma_samples[] = { 0, 1, 2, 16, 64, 128, 192, 254, 255 };
	uint32_t indices[MAX_COLORS], chars[MAX_COLORS];
	uint32_t rgb[MAX_COLORS * 4];
	uint8_t translations[MAX_COLORS * MAX_ATTR];
	const char *names[MAX_COLORS];
	size_t i, j;
	for (i = 0; i < MAX_COLORS; i++) {
		names[i] = color_table[i].name;
		chars[i] = (uint32_t)(uint8_t)color_table[i].index_char;
		indices[i] = (uint32_t)color_char_to_attr(color_table[i].index_char);
		for (j = 0; j < MAX_ATTR; j++) translations[i * MAX_ATTR + j] = color_table[i].color_translate[j];
		for (j = 0; j < 4; j++) rgb[i * 4 + j] = angband_color_table[i][j];
	}
	case_start(v, "names-chars-rgb-and-translations");
	field_string_array(v, "names", names, MAX_COLORS);
	field_uint_array(v, "index_chars", chars, MAX_COLORS);
	field_uint_array(v, "char_to_attr", indices, MAX_COLORS);
	field_u8_array(v, "translations_row_major", translations, MAX_COLORS * MAX_ATTR);
	field_uint_array(v, "rgba_row_major", rgb, MAX_COLORS * 4);
	case_end(v);
	for (i = 0; i < MAX_COLORS; i++) {
		case_start(v, color_table[i].name);
		field_uint(v, "index", i);
		field_int(v, "text_to_attr", color_text_to_attr(color_table[i].name));
		field_string(v, "attr_to_text", attr_to_text((uint8_t)i));
		{
			uint32_t values[MAX_ATTR];
			for (j = 0; j < MAX_ATTR; j++) values[j] = get_color((uint8_t)i, (int)j, 16);
			field_uint_array(v, "get_color_by_attr", values, MAX_ATTR);
		}
		case_end(v);
	}
	for (i = 0; i < N_ELEMENTS(gammas); i++) {
		uint32_t samples[N_ELEMENTS(gamma_samples)];
		uint64_t hash = 14695981039346656037ULL;
		char name[40], digest[17];
		build_gamma_table(gammas[i]);
		for (j = 0; j < 256; j++) hash_u32(&hash, gamma_table[j]);
		for (j = 0; j < N_ELEMENTS(gamma_samples); j++) samples[j] = gamma_table[gamma_samples[j]];
		hash_string(digest, hash);
		snprintf(name, sizeof(name), "gamma-%d", gammas[i]);
		case_start(v, name);
		field_int(v, "gamma", gammas[i]);
		field_size_array(v, "sample_indices", gamma_samples, N_ELEMENTS(gamma_samples));
		field_uint_array(v, "samples", samples, N_ELEMENTS(samples));
		field_string(v, "table_fnv1a64_le_u32", digest);
		case_end(v);
	}
}

static void capture_utf8_clip(struct vector *v, const char *text)
{
	static const size_t clips[] = { 0, 1, 2, 3, 5, 10 };
	case_start(v, text);
	field_string(v, "input", text);
	field_uint(v, "codepoints", utf8_strlen(text));
	for (size_t i = 0; i < N_ELEMENTS(clips); i++) {
		char buffer[128];
		char key[32];
		my_strcpy(buffer, text, sizeof(buffer));
		utf8_clipto(buffer, clips[i]);
		snprintf(key, sizeof(key), "clip-%zu", clips[i]);
		field_string(v, key, buffer);
	}
	case_end(v);
}

static void capture_wide_printability(struct vector *v)
{
	const uint32_t limit = 0x110000;
	const uint32_t outside[] = { 0x110000, 0x1fffff, 0x7fffffff, UINT32_MAX };
	int32_t outside_results[N_ELEMENTS(outside)];
	uint32_t start = 0;
	int classification = 0;
	bool comma = false;
	case_start(v, "text-iswprint-c-utf8");
	field_string(v, "locale", setlocale(LC_CTYPE, NULL));
	field_uint(v, "unicode_limit", limit);
	fputs(", \"printable_ranges\": [", v->file);
	for (uint32_t wc = 0; wc <= limit; ++wc) {
		int current = wc < limit ? text_iswprint(wc) : 0;
		if (current == classification) continue;
		if (classification != 0) {
			fprintf(v->file, "%s[%" PRIu32 ", %" PRIu32 ", %d]",
				comma ? ", " : "", start, wc - 1, classification);
			comma = true;
		}
		start = wc;
		classification = current;
	}
	fputc(']', v->file);
	for (size_t i = 0; i < N_ELEMENTS(outside); ++i) {
		outside_results[i] = text_iswprint(outside[i]);
	}
	field_uint_array(v, "outside_unicode", outside, N_ELEMENTS(outside));
	field_i32_array(v, "outside_result", outside_results, N_ELEMENTS(outside));
	case_end(v);
}

static void capture_util(struct vector *v)
{
	static const char *const utf8[] = { "Test", "Lómin", "åéïø", "$¢€𐍈𐑙" };
	size_t i;
	for (i = 0; i < N_ELEMENTS(utf8); i++) capture_utf8_clip(v, utf8[i]);
	case_start(v, "utf8-forward-and-backward-offsets");
	{
		char buffer[] = "$¢€𐍈𐑙";
		int offsets[] = { 0, 1, 3, 6, 10, 14 };
		int32_t forward[7], backward[7];
		char *end = buffer + offsets[5];
		forward[0] = (int32_t)(utf8_fskip(buffer, 0, NULL) - buffer);
		forward[1] = (int32_t)(utf8_fskip(buffer, 1, NULL) - buffer);
		forward[2] = (int32_t)(utf8_fskip(buffer, 3, NULL) - buffer);
		forward[3] = (int32_t)(utf8_fskip(buffer, 5, NULL) - buffer);
		forward[4] = utf8_fskip(buffer, 6, NULL) ? 99 : -1;
		forward[5] = (int32_t)(utf8_fskip(buffer + 3, 0, NULL) - buffer);
		forward[6] = (int32_t)(utf8_fskip(buffer + 4, 0, NULL) - buffer);
		backward[0] = (int32_t)(utf8_rskip(end - 4, 1, buffer) - buffer);
		backward[1] = (int32_t)(utf8_rskip(end - 4, 3, buffer) - buffer);
		backward[2] = (int32_t)(utf8_rskip(end - 4, 4, buffer) - buffer);
		backward[3] = utf8_rskip(end - 4, 5, buffer) ? 99 : -1;
		backward[4] = (int32_t)(utf8_rskip(end, 0, buffer) - buffer);
		backward[5] = (int32_t)(utf8_rskip(end - 2, 0, buffer) - buffer);
		backward[6] = utf8_rskip(end - 4, 99, buffer) ? 99 : -1;
		field_i32_array(v, "forward", forward, 7);
		field_i32_array(v, "backward", backward, 7);
	}
	case_end(v);
	case_start(v, "utf32-to-utf8-limits-and-invalid");
	{
		uint32_t valid[] = { 0x24, 0xa2, 0x20ac, 0x10348, 0x10459 };
		uint32_t invalid[] = { 0xd800, 0xda12, 0xdfff, 0x110000 };
		size_t limits[] = { 0, 1, 4, 32 };
		field_uint_array(v, "valid_input", valid, 5);
		field_uint_array(v, "invalid_input", invalid, 4);
		for (i = 0; i < N_ELEMENTS(limits); i++) {
			char out[32], before[32], key[40];
			size_t converted = 99, written;
			/* The last byte stays NUL: a limit of 0 writes nothing (not even a
			 * terminator), and field_string must not read past the array. */
			memset(out, 'a', sizeof(out) - 1);
			out[sizeof(out) - 1] = '\0';
			memcpy(before, out, sizeof(out));
			written = utf32_to_utf8(out, limits[i], valid, 5, &converted);
			snprintf(key, sizeof(key), "valid-limit-%zu-text", limits[i]);
			field_string(v, key, out);
			if (limits[i] == 0) {
				field_bool(v, "valid-limit-0-untouched",
					memcmp(out, before, sizeof(out)) == 0);
			}
			snprintf(key, sizeof(key), "valid-limit-%zu-written", limits[i]);
			field_uint(v, key, written);
			snprintf(key, sizeof(key), "valid-limit-%zu-converted", limits[i]);
			field_uint(v, key, converted);
		}
		for (i = 0; i < 4; i++) {
			char out[32], key[40];
			size_t converted = 99, written;
			memset(out, 'a', sizeof(out));
			written = utf32_to_utf8(out, sizeof(out), &invalid[i], 1, &converted);
			snprintf(key, sizeof(key), "invalid-%u-written", invalid[i]);
			field_uint(v, key, written);
			snprintf(key, sizeof(key), "invalid-%u-converted", invalid[i]);
			field_uint(v, key, converted);
		}
	}
	case_end(v);
	case_start(v, "string-hashes-and-comparisons");
	{
		const char *strings[] = { "", "a", "Angband", "angband", "Lómin", "$¢€𐍈𐑙" };
		uint32_t hashes[6];
		for (i = 0; i < 6; i++) hashes[i] = djb2_hash(strings[i]);
		field_string_array(v, "inputs", strings, 6);
		field_uint_array(v, "djb2", hashes, 6);
		field_int(v, "icmp", my_stricmp("AnGbAnD", "angband"));
		field_int(v, "nicmp", my_strnicmp("AnGbAnDx", "angbandY", 7));
		field_string(v, "stristr", my_stristr("The Angband Game", "angband"));
		field_bool(v, "prefix", prefix("Angband", "Ang"));
		field_bool(v, "prefix_i", prefix_i("Angband", "ang"));
		field_bool(v, "suffix", suffix("Angband", "band"));
		field_bool(v, "suffix_i", suffix_i("Angband", "BAND"));
		field_bool(v, "spaces", contains_only_spaces(" \t\n"));
		field_bool(v, "vowel-a", is_a_vowel('a'));
		field_bool(v, "vowel-z", is_a_vowel('z'));
	}
	case_end(v);
	case_start(v, "copy-append-case-and-escapes");
	{
		char copy[8], append[8] = "ab", cap[] = "aNG bAND", skip[] = "xxabc;def", escaped[] = "a\\nb", unescaped[] = "\\\\test\\z\\xa0\\n4\\xFd";
		size_t copy_result, append_result;
		copy_result = my_strcpy(copy, "overflow", sizeof(copy));
		append_result = my_strcat(append, "123456", sizeof(append));
		my_strcap(cap);
		strskip(skip, 'x', ';');
		strescape(escaped, 'n');
		strunescape(unescaped);
		field_uint(v, "copy_result", copy_result);
		field_string(v, "copy", copy);
		field_uint(v, "append_result", append_result);
		field_string(v, "append", append);
		field_string(v, "capitalized", cap);
		field_string(v, "skip", skip);
		field_string(v, "escaped", escaped);
		field_hex(v, "unescaped_bytes", unescaped, strlen(unescaped));
		field_int(v, "hex_valid", hex_str_to_int("1Ba0"));
		field_int(v, "hex_invalid", hex_str_to_int("5z2"));
	}
	case_end(v);
	case_start(v, "guarded-arithmetic-and-rational");
	{
		int values[] = {
			add_guardi(INT_MAX, 1), add_guardi(INT_MIN, -1), add_guardi(20, 30),
			sub_guardi(INT_MIN, 1), sub_guardi(INT_MAX, -1), sub_guardi(20, 30),
			add_guardi16(32767, 1), add_guardi16(-32768, -1),
			sub_guardi16(-32768, 1), sub_guardi16(32767, -1),
			(int)gcd(48, 18), (int)gcd(17, 5)
		};
		struct my_rational a = my_rational_construct(6, 12);
		struct my_rational b = my_rational_construct(4, 9);
		struct my_rational product = my_rational_product(&a, &b);
		struct my_rational sum = my_rational_sum(&a, &b);
		unsigned int remainder = 99;
		unsigned int scaled = my_rational_to_uint(&sum, 100, &remainder);
		int nums[] = { 1, 2, 4, 8 };
		struct my_rational fraction;
		int average = mean(nums, 4, &fraction);
		field_int_array(v, "values", values, N_ELEMENTS(values));
		field_uint_array(v, "construct", (uint32_t[]){ a.n, a.d }, 2);
		field_uint_array(v, "product", (uint32_t[]){ product.n, product.d }, 2);
		field_uint_array(v, "sum", (uint32_t[]){ sum.n, sum.d }, 2);
		field_uint(v, "scaled", scaled);
		field_uint(v, "remainder", remainder);
		field_int(v, "mean", average);
		field_uint_array(v, "mean_fraction", (uint32_t[]){ fraction.n, fraction.d }, 2);
		average = variance(nums, 4, true, false, &fraction);
		field_int(v, "variance", average);
		field_uint_array(v, "variance_fraction", (uint32_t[]){ fraction.n, fraction.d }, 2);
	}
	case_end(v);
	capture_wide_printability(v);
}

static void capture_message_case(struct vector *v)
{
	size_t count, i;
	const char **texts;
	int *types, *counts, *colors;
	messages_free();
	messages_init();
	message_color_define(MSG_HIT, COLOUR_RED);
	message_color_define(MSG_STORE1, COLOUR_ORANGE);
	msg("Hello %s", "world");
	msgt(MSG_HIT, "Hit %d", 3);
	msgt(MSG_HIT, "Hit %d", 3);
	msg("Next");
	msgt(MSG_HIT, "Hit %d", 3);
	msgt(MSG_STORE1, "Bought");
	case_start(v, "formatted-repeat-type-and-colour");
	field_int(v, "lookup_hit", message_lookup_by_name("hit"));
	field_int(v, "lookup_hit_sound", message_lookup_by_sound_name("hit"));
	field_string(v, "hit_sound", message_sound_name(MSG_HIT));
	field_int(v, "hit_type_color", message_type_color(MSG_HIT));
	count = messages_num();
	texts = mem_zalloc(count * sizeof(*texts));
	types = mem_zalloc(count * sizeof(*types));
	counts = mem_zalloc(count * sizeof(*counts));
	colors = mem_zalloc(count * sizeof(*colors));
	for (i = 0; i < count; i++) {
		texts[i] = message_str((uint16_t)i);
		types[i] = message_type((uint16_t)i);
		counts[i] = message_count((uint16_t)i);
		colors[i] = message_color((uint16_t)i);
	}
	field_uint(v, "count", count);
	field_string_array(v, "texts_newest_first", texts, count);
	field_int_array(v, "types", types, count);
	field_int_array(v, "repeat_counts", counts, count);
	field_int_array(v, "colors", colors, count);
	mem_free(texts); mem_free(types); mem_free(counts); mem_free(colors);
	case_end(v);
}

static void capture_message(struct vector *v)
{
	capture_message_case(v);
	messages_free();
	messages_init();
	for (int i = 0; i < 2050; i++) msgt(MSG_GENERIC, "message-%d", i);
	case_start(v, "2048-entry-eviction");
	field_uint(v, "count", messages_num());
	field_string(v, "newest", message_str(0));
	field_string(v, "oldest", message_str(messages_num() - 1));
	field_uint(v, "newest_repeat", message_count(0));
	case_end(v);
}

static const char *const vector_commands[] = {
	"vec-rng", "vec-dice", "vec-expr", "vec-bitflag", "vec-queue",
	"vec-quark", "vec-textblock", "vec-form", "vec-color", "vec-util",
	"vec-message"
};

bool oracle_vec_z_supported(const char *command)
{
	size_t i;
	for (i = 0; i < N_ELEMENTS(vector_commands); i++)
		if (streq(command, vector_commands[i])) return true;
	return false;
}

/* The Z-layer state a capture overwrites (T2.27, the M1 review's finding F14).
 *
 * A vector replaces the RNG, the quarks and the message buffer with its own
 * (vec_z.c:capture_rng_mode, capture_quark, capture_message_case) and used to leave
 * them so, which made a case that captured and then played a different game from
 * one that only played. oracle_vec_z() now takes a copy first and puts it back, so
 * the game that follows sees exactly the state it would have seen without the
 * capture. What a capture cannot undo is said where it matters:
 *  - rng.log (a trace Debug build) is a log of draws, and keeps the capture's;
 *    the state, and so every observation line's random digest, is restored;
 *  - the trace's list of messages for the next observation has no reset, so
 *    vec-message refuses to run after birth in a trace build.
 * messages.log is silenced for the capture: borgh_message_hook is set aside. */
struct z_state {
	bool quick;
	uint32_t value;
	uint32_t index;
	uint32_t state[RAND_DEG];
	size_t n_quarks;
	char **quarks; /* quarks 1 .. n_quarks; quark 0 is reserved */
	size_t n_messages;
	struct { char *text; uint16_t type; uint16_t count; } *messages; /* oldest first */
	uint8_t colors[MSG_MAX];
};

static void z_state_save(struct z_state *saved)
{
	size_t i;
	memset(saved, 0, sizeof(*saved));
	saved->quick = Rand_quick;
	saved->value = Rand_value;
	saved->index = state_i;
	memcpy(saved->state, STATE, sizeof(saved->state));
	while (quark_str(saved->n_quarks + 1)) saved->n_quarks++;
	saved->quarks = mem_zalloc((saved->n_quarks + 1) * sizeof(*saved->quarks));
	for (i = 1; i <= saved->n_quarks; i++) saved->quarks[i] = string_make(quark_str(i));
	saved->n_messages = messages_num();
	saved->messages = mem_zalloc((saved->n_messages + 1) * sizeof(*saved->messages));
	for (i = 0; i < saved->n_messages; i++) {
		uint16_t age = (uint16_t)(saved->n_messages - 1 - i); /* oldest first */
		saved->messages[i].text = string_make(message_str(age));
		saved->messages[i].type = message_type(age);
		saved->messages[i].count = message_count(age);
	}
	for (i = 0; i < MSG_MAX; i++) saved->colors[i] = message_type_color((uint16_t)i);
}

static void z_state_free(struct z_state *saved)
{
	size_t i;
	for (i = 1; i <= saved->n_quarks; i++) string_free(saved->quarks[i]);
	for (i = 0; i < saved->n_messages; i++) string_free(saved->messages[i].text);
	mem_free(saved->quarks);
	mem_free(saved->messages);
}

static bool z_rng_equal(const struct z_state *a, const struct z_state *b)
{
	return a->quick == b->quick && a->value == b->value && a->index == b->index &&
		!memcmp(a->state, b->state, sizeof(a->state));
}

static bool z_quarks_equal(const struct z_state *a, const struct z_state *b)
{
	size_t i;
	if (a->n_quarks != b->n_quarks) return false;
	for (i = 1; i <= a->n_quarks; i++)
		if (!streq(a->quarks[i], b->quarks[i])) return false;
	return true;
}

static bool z_messages_equal(const struct z_state *a, const struct z_state *b)
{
	size_t i;
	if (a->n_messages != b->n_messages || memcmp(a->colors, b->colors, sizeof(a->colors)))
		return false;
	for (i = 0; i < a->n_messages; i++)
		if (!streq(a->messages[i].text, b->messages[i].text) ||
			a->messages[i].type != b->messages[i].type ||
			a->messages[i].count != b->messages[i].count)
			return false;
	return true;
}

/* Everything the capture may have changed is the same again, field for field. */
static bool z_state_equal(const struct z_state *a, const struct z_state *b)
{
	return z_rng_equal(a, b) && z_quarks_equal(a, b) && z_messages_equal(a, b);
}

static void z_restore_rng(const struct z_state *saved)
{
	Rand_quick = saved->quick;
	Rand_value = saved->value;
	state_i = saved->index;
	memcpy(STATE, saved->state, sizeof(saved->state));
}

static void z_restore_quarks(const struct z_state *saved)
{
	size_t i;
	quarks_free();
	quarks_init();
	for (i = 1; i <= saved->n_quarks; i++) (void)quark_add(saved->quarks[i]);
}

/* Only a capture that changed the buffer needs this: each message_add() reaches
 * the trace's pending list in a trace build, so an unchanged buffer is left alone. */
static void z_restore_messages(const struct z_state *saved)
{
	size_t i;
	uint16_t n;
	messages_free();
	messages_init();
	for (i = 0; i < MSG_MAX; i++)
		if (saved->colors[i] != COLOUR_WHITE) message_color_define((uint16_t)i, saved->colors[i]);
	for (i = 0; i < saved->n_messages; i++) {
		message_add(saved->messages[i].text, saved->messages[i].type);
		/* a repeat of the newest message only raises its count */
		for (n = 1; n < saved->messages[i].count; n++)
			message_add(saved->messages[i].text, saved->messages[i].type);
	}
}

static bool capture_command(const char *command, const char *output_directory)
{
	struct vector v;
	bool okay = false;
	if (!oracle_vec_z_supported(command) || !vector_open(&v, command, output_directory))
		return false;
	if (streq(command, "vec-rng")) capture_rng(&v);
	else if (streq(command, "vec-dice")) capture_dice(&v);
	else if (streq(command, "vec-expr")) capture_expr(&v);
	else if (streq(command, "vec-bitflag")) capture_bitflag(&v);
	else if (streq(command, "vec-queue")) capture_queue(&v);
	else if (streq(command, "vec-quark")) capture_quark(&v);
	else if (streq(command, "vec-textblock")) capture_textblock(&v);
	else if (streq(command, "vec-form")) capture_form(&v);
	else if (streq(command, "vec-color")) capture_color(&v);
	else if (streq(command, "vec-util")) capture_util(&v);
	else if (streq(command, "vec-message")) capture_message(&v);
	okay = vector_close(&v);
	return okay;
}

bool oracle_vec_z(const char *command, const char *output_directory)
{
	bool okay;
	if (!oracle_vec_z_supported(command)) return false;
	/* vec-message is a capture for a case that does not play. Its msg() calls reach
	 * the live display, whose -more- prompt would take a key meant for the game, and,
	 * in a trace build, the trace's pending message list, which the next observation
	 * prints and which cannot be emptied from here (the message_add() calls that
	 * restore the buffer go there too, so a trace build also needs an empty buffer). */
	if (streq(command, "vec-message") && character_generated) {
		fprintf(stderr, "vec-message cannot run after birth: its messages would reach the display "
			"and the trace; capture it in a case that does not play\n");
		return false;
	}
#ifdef ANGBAND_TRACE
	if (streq(command, "vec-message") && messages_num() > 0) {
		fprintf(stderr, "vec-message cannot run in a trace build with messages already in the "
			"buffer: restoring them would repeat them in the next observation line\n");
		return false;
	}
#endif
	{
		struct z_state saved, after;
		void (*message_hook)(const char *str, uint16_t type) = borgh_message_hook;
		z_state_save(&saved);
		borgh_message_hook = NULL; /* the capture's messages are not the game's */
		okay = capture_command(command, output_directory);
		z_state_save(&after);
		if (!z_rng_equal(&saved, &after)) z_restore_rng(&saved);
		if (!z_quarks_equal(&saved, &after)) z_restore_quarks(&saved);
		if (!z_messages_equal(&saved, &after)) z_restore_messages(&saved);
		z_state_free(&after);
		borgh_message_hook = message_hook;
		/* The restoration is checked every time, not assumed. */
		z_state_save(&after);
		if (!z_state_equal(&saved, &after)) {
			fprintf(stderr, "%s did not restore the RNG, quark or message state\n", command);
			okay = false;
		}
		z_state_free(&after);
		z_state_free(&saved);
	}
	return okay;
}
