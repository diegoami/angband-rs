/* Included in a scratch copy of the upstream object/info test after its headers. */
#include <inttypes.h>
#include <limits.h>
#include "game-world.h"
#include "z-rand.h"

static FILE *tape;
static FILE *damage_inputs;
static FILE *damage_results;
static bool replay_samples;
static unsigned int damage_case;
static const char *pending_query;
static int pending_query_line;
static const int *pending_normal;
static const int *pending_brands;
static const int *pending_slays;
static const int *pending_first_operand;
static const int *pending_second_operand;

static void tape_failure(const char *reason)
{
	fprintf(stderr, "object/info tape: %s\n", reason);
	_Exit(EXIT_FAILURE);
}

static void close_tape(void)
{
	if (replay_samples) {
		char extra;
		if (fscanf(tape, " %c", &extra) != EOF || ferror(tape)) {
			tape_failure("data remains after the last assertion");
		}
	}
	if (pending_query) {
		tape_failure("damage query has no final sample assertion");
	}
	if (fclose(damage_results) != 0 || fclose(damage_inputs) != 0 || fclose(tape) != 0) {
		tape_failure("cannot close capture files");
	}
}

static void open_tape(void)
{
	const char *mode = getenv("ANGBAND_OBJECT_INFO_TAPE_MODE");
	const char *path = getenv("ANGBAND_OBJECT_INFO_TAPE");
	const char *inputs = getenv("ANGBAND_OBJECT_INFO_DAMAGE_INPUTS");
	const char *results = getenv("ANGBAND_OBJECT_INFO_DAMAGE_RESULTS");
	if (!mode || !path || !inputs || !results || (strcmp(mode, "record") && strcmp(mode, "replay"))) {
		tape_failure("expected tape, damage input, and damage result paths and record or replay mode");
	}
	replay_samples = !strcmp(mode, "replay");
	tape = fopen(path, replay_samples ? "r" : "wx");
	damage_inputs = fopen(inputs, "wx");
	damage_results = fopen(results, "wx");
	if (!tape || !damage_inputs || !damage_results || atexit(close_tape)) {
		tape_failure("cannot open capture files");
	}
	if (sizeof(double) != sizeof(uint64_t)) {
		tape_failure("expected binary64 statistics");
	}
	Rand_quick = false;
	Rand_value = 0;
	state_i = 0;
	Rand_state_init(1);
}

static void record_sample(double average, double variance)
{
	uint64_t average_bits, variance_bits;
	int i;
	memcpy(&average_bits, &average, sizeof(average_bits));
	memcpy(&variance_bits, &variance, sizeof(variance_bits));
	fprintf(tape, "sample %016" PRIx64 " %016" PRIx64 " %d %" PRIu32 " %" PRIu32,
		average_bits, variance_bits, Rand_quick, Rand_value, state_i);
	for (i = 0; i < RAND_DEG; ++i) {
		fprintf(tape, " %" PRIu32, STATE[i]);
	}
	fputc('\n', tape);
	if (ferror(tape)) {
		tape_failure("cannot write sample");
	}
}

static void replay_sample(double *average, double *variance)
{
	uint64_t average_bits, variance_bits;
	int quick, i;
	if (fscanf(tape, " sample %16" SCNx64 " %16" SCNx64 " %d %" SCNu32 " %" SCNu32,
		&average_bits, &variance_bits, &quick, &Rand_value, &state_i) != 5 ||
		(quick != 0 && quick != 1) || state_i >= RAND_DEG) {
		tape_failure("invalid sample or RNG cursor");
	}
	for (i = 0; i < RAND_DEG; ++i) {
		if (fscanf(tape, " %" SCNu32, &STATE[i]) != 1) {
			tape_failure("invalid RNG checkpoint");
		}
	}
	Rand_quick = quick;
	memcpy(average, &average_bits, sizeof(*average));
	memcpy(variance, &variance_bits, sizeof(*variance));
}

static void damage_write_id(bool has_id, unsigned int id)
{
	if (has_id) {
		fprintf(damage_inputs, "%u", id);
	} else {
		fputs("null", damage_inputs);
	}
}

static void damage_write_ints(const int *values, size_t count)
{
	size_t i;
	fputc('[', damage_inputs);
	for (i = 0; i < count; ++i) {
		fprintf(damage_inputs, "%s%d", i ? "," : "", values[i]);
	}
	fputc(']', damage_inputs);
}

static void damage_write_shorts(const int16_t *values, size_t count)
{
	size_t i;
	fputc('[', damage_inputs);
	for (i = 0; i < count; ++i) {
		fprintf(damage_inputs, "%s%d", i ? "," : "", values[i]);
	}
	fputc(']', damage_inputs);
}

static void damage_write_flags(const bitflag *flags, size_t count)
{
	size_t i;
	fputc('[', damage_inputs);
	for (i = 0; i < count; ++i) {
		fprintf(damage_inputs, "%s%u", i ? "," : "", (unsigned int)flags[i]);
	}
	fputc(']', damage_inputs);
}

/* An allocated but empty selection can count as an off-weapon property. */
static void damage_write_selection(const bool *values, size_t count)
{
	size_t i;
	const char *separator = "";
	if (!values) {
		fputs("null", damage_inputs);
		return;
	}
	fputc('[', damage_inputs);
	for (i = 0; i < count; ++i) {
		if (values[i]) {
			fprintf(damage_inputs, "%s%zu", separator, i);
			separator = ",";
		}
	}
	fputc(']', damage_inputs);
}

static void damage_write_elements(const struct element_info *values)
{
	int i;
	const char *separator = "";
	fputc('[', damage_inputs);
	for (i = 0; i < ELEM_MAX; ++i) {
		if (values[i].res_level || values[i].flags) {
			fprintf(damage_inputs, "%s[%d,%d,%u]", separator, i,
				values[i].res_level, (unsigned int)values[i].flags);
			separator = ",";
		}
	}
	fputc(']', damage_inputs);
}

static void damage_write_curses(const struct curse_data *values)
{
	int i;
	const char *separator = "";
	if (!values) {
		fputs("null", damage_inputs);
		return;
	}
	fputc('[', damage_inputs);
	for (i = 1; i < z_info->curse_max; ++i) {
		if (values[i].power || values[i].timeout) {
			fprintf(damage_inputs, "%s[%d,%d,%d]", separator, i,
				values[i].power, values[i].timeout);
			separator = ",";
		}
	}
	fputc(']', damage_inputs);
}

static void write_damage_object(const struct object *obj)
{
	if (!obj) {
		fputs("null", damage_inputs);
		return;
	}
	fputs("{\"kind\":", damage_inputs);
	damage_write_id(obj->kind != NULL, obj->kind ? obj->kind->kidx : 0);
	fputs(",\"aware\":", damage_inputs);
	fputs(!obj->kind ? "null" : obj->kind->aware ? "true" : "false", damage_inputs);
	fputs(",\"ego\":", damage_inputs);
	damage_write_id(obj->ego != NULL, obj->ego ? obj->ego->eidx : 0);
	fputs(",\"artifact\":", damage_inputs);
	damage_write_id(obj->artifact != NULL, obj->artifact ? obj->artifact->aidx : 0);
	fprintf(damage_inputs,
		",\"tval\":%d,\"sval\":%d,\"number\":%d,\"dd\":%d,\"ds\":%d,"
		"\"pval\":%d,\"weight\":%d,\"ac\":%d,\"to_a\":%d,\"to_h\":%d,\"to_d\":%d,"
		"\"timeout\":%d,\"notice\":%u,\"flags\":",
		obj->tval, obj->sval, obj->number, obj->dd, obj->ds,
		obj->pval, obj->weight, obj->ac, obj->to_a, obj->to_h, obj->to_d,
		obj->timeout, (unsigned int)obj->notice);
	damage_write_flags(obj->flags, OF_SIZE);
	fputs(",\"modifiers\":", damage_inputs);
	damage_write_shorts(obj->modifiers, OBJ_MOD_MAX);
	fputs(",\"elements\":", damage_inputs);
	damage_write_elements(obj->el_info);
	fputs(",\"brands\":", damage_inputs);
	damage_write_selection(obj->brands, z_info->brand_max);
	fputs(",\"slays\":", damage_inputs);
	damage_write_selection(obj->slays, z_info->slay_max);
	fputs(",\"curses\":", damage_inputs);
	damage_write_curses(obj->curses);
	fputc('}', damage_inputs);
}

static void write_damage_pair(const struct object *obj)
{
	if (!obj) {
		fputs("null", damage_inputs);
		return;
	}
	fputc('[', damage_inputs);
	write_damage_object(obj);
	fputc(',', damage_inputs);
	write_damage_object(obj->known);
	fputc(']', damage_inputs);
}

static void write_damage_player(const struct player *p)
{
	const struct player_state *state = &p->state;
	const char *separator = "";
	int i;

	fprintf(damage_inputs, "{\"race\":%u,\"class\":%u,\"shape\":",
		p->race->ridx, p->class->cidx);
	damage_write_id(p->shape != NULL, p->shape ? (unsigned int)p->shape->sidx : 0);
	fprintf(damage_inputs,
		",\"level\":%d,\"depth\":%d,\"total_weight\":%d,\"mana\":[%d,%d,%d],"
		"\"character_dungeon\":%s,\"birth_percent_damage\":%s,\"stat_cur\":",
		p->lev, p->depth, p->upkeep->total_weight, p->msp, p->csp, p->csp_frac,
		character_dungeon ? "true" : "false", OPT(p, birth_percent_damage) ? "true" : "false");
	damage_write_shorts(p->stat_cur, STAT_MAX);
	fputs(",\"stat_max\":", damage_inputs);
	damage_write_shorts(p->stat_max, STAT_MAX);
	fputs(",\"timed\":[", damage_inputs);
	for (i = 0; i < TMD_MAX; ++i) {
		if (p->timed[i]) {
			fprintf(damage_inputs, "%s[%d,%d]", separator, i, p->timed[i]);
			separator = ",";
		}
	}
	fprintf(damage_inputs,
		"],\"state\":{\"to_h\":%d,\"to_d\":%d,\"ammo_mult\":%d,\"ammo_tval\":%d,"
		"\"num_blows\":%d,\"num_shots\":%d,\"bless_wield\":%s,\"stat_ind\":",
		state->to_h, state->to_d, state->ammo_mult, state->ammo_tval,
		state->num_blows, state->num_shots, state->bless_wield ? "true" : "false");
	damage_write_ints(state->stat_ind, STAT_MAX);
	fputs(",\"skills\":", damage_inputs);
	damage_write_ints(state->skills, SKILL_MAX);
	fputs(",\"pflags\":", damage_inputs);
	damage_write_flags(state->pflags, PF_SIZE);
	fputs("},\"learned\":", damage_inputs);
	write_damage_object(p->obj_k);
	fprintf(damage_inputs,
		",\"alternate_critical_dice\":[[%u,%u],[%u,%u]],"
		"\"weapon_slot\":%d,\"shooting_slot\":%d,\"slot_types\":[",
		z_info->o_m_max_added.n, z_info->o_m_max_added.d,
		z_info->o_r_max_added.n, z_info->o_r_max_added.d,
		slot_by_name(player, "weapon"), slot_by_name(player, "shooting"));
	for (i = 0; i < p->body.count; ++i) {
		fprintf(damage_inputs, "%s%u", i ? "," : "", (unsigned int)p->body.slots[i].type);
	}
	fputs("]}", damage_inputs);
}

static void forward_damage_slot(int value, int *output)
{
	if (value == INT_MIN) {
		fputs("null", damage_results);
	} else {
		*output = value;
		fprintf(damage_results, "%d", value);
	}
}

static void forward_damage_slots(const int *values, int *outputs, int count)
{
	int i;
	fputc('[', damage_results);
	for (i = 0; i < count; ++i) {
		if (i) {
			fputc(',', damage_results);
		}
		forward_damage_slot(values[i], &outputs[i]);
	}
	fputc(']', damage_results);
}

static bool capture_damage(const char *function, int line, bool alternate,
		const struct object *obj, int *normal, int *brands, int *slays,
		bool *nonweapon, bool thr)
{
	int i, target_slot = -1;
	int captured_normal = INT_MIN;
	int captured_brands[z_info->brand_max];
	int captured_slays[z_info->slay_max];
	bool captured_nonweapon = false;
	bool present;
	const char *query = alternate ? "o_obj_known_damage" : "obj_known_damage";
	if (pending_query) {
		tape_failure("damage query has no following sample assertion");
	}
	if (damage_case == 0) {
		fprintf(damage_inputs,
			"{\"brands\":%d,\"slays\":%d,\"curses\":%d,\"timed\":%d,"
			"\"stats\":%d,\"skills\":%d,\"modifiers\":%d,\"elements\":%d,"
			"\"flag_bytes\":%zu,\"player_flag_bytes\":%zu}\n",
			z_info->brand_max, z_info->slay_max, z_info->curse_max, TMD_MAX,
			STAT_MAX, SKILL_MAX, OBJ_MOD_MAX, ELEM_MAX, (size_t)OF_SIZE, (size_t)PF_SIZE);
	}
	if (!obj || !obj->known) {
		tape_failure("expected a paired damage target");
	}
	for (i = 0; i < player->body.count; ++i) {
		if (player->body.slots[i].obj == obj) {
			if (target_slot >= 0) {
				tape_failure("damage target is assigned to multiple equipment slots");
			}
			target_slot = i;
		}
	}
	pending_query = function;
	pending_query_line = line;
	pending_normal = normal;
	pending_brands = brands;
	pending_slays = slays;
	fprintf(damage_inputs,
		"{\"case\":%u,\"group\":\"%s\",\"query_line\":%d,\"query\":\"%s\","
		"\"throw\":%s,\"target_slot\":",
		damage_case, function, line, query,
		thr ? "true" : "false");
	damage_write_id(target_slot >= 0, (unsigned int)target_slot);
	fputs(",\"target\":", damage_inputs);
	write_damage_pair(obj);
	fputs(",\"player\":", damage_inputs);
	write_damage_player(player);
	fputs(",\"equipment\":[", damage_inputs);
	for (i = 0; i < player->body.count; ++i) {
		if (i) {
			fputc(',', damage_inputs);
		}
		write_damage_pair(player->body.slots[i].obj);
	}
	fputc(']', damage_inputs);
	if (ferror(damage_inputs)) {
		tape_failure("cannot write damage input");
	}
	/* The suite's mem_alloc arrays may still contain unwritten slots. Run
	 * once with initialized outputs and forward each write to the suite. */
	for (i = 0; i < z_info->brand_max; ++i) {
		captured_brands[i] = INT_MIN;
	}
	for (i = 0; i < z_info->slay_max; ++i) {
		captured_slays[i] = INT_MIN;
	}
	present = alternate
		? o_obj_known_damage(obj, &captured_normal, captured_brands, captured_slays,
			&captured_nonweapon, thr)
		: obj_known_damage(obj, &captured_normal, captured_brands, captured_slays,
			&captured_nonweapon, thr);
	fprintf(damage_results,
		"{\"case\":%u,\"group\":\"%s\",\"query_line\":%d,\"query\":\"%s\","
		"\"throw\":%s,\"present\":%s,\"normal\":",
		damage_case++, function, line, query, thr ? "true" : "false", present ? "true" : "false");
	forward_damage_slot(captured_normal, normal);
	fputs(",\"brands\":", damage_results);
	forward_damage_slots(captured_brands, brands, z_info->brand_max);
	fputs(",\"slays\":", damage_results);
	forward_damage_slots(captured_slays, slays, z_info->slay_max);
	fputs(",\"off_weapon\":", damage_results);
	/* Both pinned queries write off-weapon and normal after the unknown-dice exit. */
	if (captured_normal == INT_MIN) {
		fputs("null", damage_results);
	} else {
		*nonweapon = captured_nonweapon;
		fputs(captured_nonweapon ? "true" : "false", damage_results);
	}
	return present;
}

static int damage_selection_index(const int *slots, int count, const int *selected)
{
	int i;
	for (i = 0; i < count; ++i) {
		if (selected == &slots[i]) {
			return i;
		}
	}
	return -1;
}

static void remember_damage_operands(const int *first, const int *second)
{
	if (!pending_query || pending_first_operand || !first) {
		tape_failure("damage assignment does not match the preceding damage query");
	}
	pending_first_operand = first;
	pending_second_operand = second;
}

static void write_damage_operand(const int *selected)
{
	const char *selection = "normal";
	int selection_index = -1;
	if (selected != pending_normal) {
		selection_index = damage_selection_index(pending_brands, z_info->brand_max, selected);
		selection = "brand";
		if (selection_index < 0) {
			selection_index = damage_selection_index(pending_slays, z_info->slay_max, selected);
			selection = "slay";
		}
		if (selection_index < 0) {
			tape_failure("sample assertion does not select a damage output slot");
		}
	}
	fprintf(damage_inputs, "{\"kind\":\"%s\",\"index\":", selection);
	damage_write_id(selection_index >= 0, (unsigned int)selection_index);
	fputc('}', damage_inputs);
}

static void check_prediction(const char *function, int line, int prediction, const int *selected)
{
	if (!pending_query || strcmp(function, pending_query) || line <= pending_query_line) {
		tape_failure("sample assertion does not match the preceding damage query");
	}
	fprintf(damage_inputs, ",\"comparison_line\":%d,\"selection\":", line);
	if (pending_first_operand) {
		const int *result = pending_first_operand;
		if (pending_second_operand && *pending_second_operand >= *result) {
			result = pending_second_operand;
		}
		if (selected != pending_normal || *result != prediction) {
			tape_failure("captured operands do not reproduce the reassigned damage");
		}
		fprintf(damage_inputs, "{\"kind\":\"%s\",\"operands\":[",
			pending_second_operand ? "max" : "copy");
		write_damage_operand(pending_first_operand);
		if (pending_second_operand) {
			fputc(',', damage_inputs);
			write_damage_operand(pending_second_operand);
		}
		fputs("]}", damage_inputs);
	} else {
		write_damage_operand(selected);
	}
	if (fputs("}\n", damage_inputs) == EOF) {
		tape_failure("cannot finish damage input");
	}
	if (fprintf(damage_results, ",\"comparison_line\":%d}\n", line) < 0 || ferror(damage_results)) {
		tape_failure("cannot finish damage result");
	}
	pending_query = NULL;
	pending_first_operand = NULL;
	pending_second_operand = NULL;
	if (replay_samples) {
		char expected_function[64];
		int expected_line, expected_prediction;
		if (fscanf(tape, " check %63s %d %d", expected_function, &expected_line,
			&expected_prediction) != 3) {
			tape_failure("invalid prediction record");
		}
		if (strcmp(function, expected_function) || line != expected_line ||
			prediction != expected_prediction) {
			fprintf(stderr, "object/info tape: %s:%d predicted %d, expected %s:%d %d\n",
				function, line, prediction, expected_function, expected_line, expected_prediction);
			_Exit(EXIT_FAILURE);
		}
	} else if (fprintf(tape, "check %s %d %d\n", function, line, prediction) < 0) {
		tape_failure("cannot write prediction");
	}
}

/* Wrap only calls in the included scratch test, keeping the pinned line numbers. */
#define obj_known_damage(obj, normal, brands, slays, nonweapon, thr) \
	capture_damage(__func__, __LINE__, false, obj, normal, brands, slays, nonweapon, thr)
#define o_obj_known_damage(obj, normal, brands, slays, nonweapon, thr) \
	capture_damage(__func__, __LINE__, true, obj, normal, brands, slays, nonweapon, thr)
