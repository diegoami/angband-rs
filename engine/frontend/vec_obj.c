/* T5.1: fixtures and serialization for existing object APIs. */
#include "vec_obj.h"

#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "game-world.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-desc.h"
#include "obj-info.h"
#include "obj-init.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-power.h"
#include "obj-randart.h"
#include "obj-tval.h"
#include "obj-util.h"
#include "player.h"
#include "ui-prefs.h"
#include "wizard.h"

#include <inttypes.h>
#include <openssl/evp.h>

#define FIXTURE_SEED UINT32_C(0x5a17)
#define FLAVOR_SEED UINT32_C(0x5eed)

struct capture {
	FILE *file;
	size_t cases;
};

static FILE *record(struct capture *capture)
{
	size_t index = capture->cases++;
	fprintf(capture->file, "%s\n    {\"name\":\"case-%zu\",", index ? "," : "", index);
	return capture->file;
}

static const char *boolean(bool value)
{
	return value ? "true" : "false";
}

static void seed_fixture(void)
{
	state_i = 0;
	Rand_value = FIXTURE_SEED;
	Rand_state_init(FIXTURE_SEED);
	Rand_quick = false;
}

static void json_string(FILE *file, const char *value)
{
	const unsigned char *p = (const unsigned char *)value;
	fputc('"', file);
	for (; *p; ++p) {
		if (*p < 0x20) fprintf(file, "\\u%04x", (unsigned)*p);
		else {
			if (*p == '"' || *p == '\\') fputc('\\', file);
			fputc(*p, file);
		}
	}
	fputc('"', file);
}

static bool write_build_id(FILE *file, FILE *identity)
{
	char line[1024];
	bool first = true;

	while (fgets(line, sizeof(line), identity)) {
		char *equals = strchr(line, '=');
		if (!equals || (!strchr(line, '\n') && !feof(identity))) return false;
		line[strcspn(line, "\r\n")] = '\0';
		*equals++ = '\0';
		fprintf(file, "%s\n    ", first ? "" : ",");
		json_string(file, line);
		fputs(": ", file);
		json_string(file, equals);
		first = false;
	}
	return !first && !ferror(identity);
}

static void write_digest(FILE *file, const unsigned char *digest, unsigned n, size_t bytes)
{
	unsigned i;
	fprintf(file, "\"bytes\":%zu,\"sha256\":\"", bytes);
	for (i = 0; i < n; ++i) fprintf(file, "%02x", (unsigned)digest[i]);
	fputc('"', file);
}

static bool hash_file(struct capture *capture, const char *name, const char *filename,
	uint32_t seed)
{
	char path[1024];
	unsigned char block[8192], digest[EVP_MAX_MD_SIZE];
	unsigned length;
	size_t n, bytes = 0;
	FILE *input, *out;
	EVP_MD_CTX *ctx;
	bool okay;

	path_build(path, sizeof(path), ANGBAND_DIR_USER, filename);
	input = fopen(path, "rb");
	if (!input) return false;
	ctx = EVP_MD_CTX_new();
	okay = ctx && EVP_DigestInit_ex(ctx, EVP_sha256(), NULL) == 1;
	while (okay && (n = fread(block, 1, sizeof(block), input)) != 0) {
		bytes += n;
		okay = EVP_DigestUpdate(ctx, block, n) == 1;
	}
	if (ferror(input)) okay = false;
	if (fclose(input)) okay = false;
	if (okay) okay = bytes > 0 && EVP_DigestFinal_ex(ctx, digest, &length) == 1;
	EVP_MD_CTX_free(ctx);
	if (remove(path)) okay = false;
	if (!okay) return false;
	out = record(capture);
	fprintf(out, "\"output\":\"%s\",\"seed\":%" PRIu32 ",", name, seed);
	write_digest(out, digest, length, bytes);
	fputc('}', out);
	return true;
}

static void write_flag_ids(FILE *file, const bitflag *flags)
{
	int flag;
	bool first = true;
	fputc('[', file);
	for (flag = of_next(flags, FLAG_START); flag != FLAG_END;
		flag = of_next(flags, flag + 1)) {
		fprintf(file, "%s%d", first ? "" : ",", flag);
		first = false;
	}
	fputc(']', file);
}

static void write_indices(FILE *file, const bool *table, int size)
{
	int i;
	bool first = true;
	fputc('[', file);
	for (i = 1; table && i < size; ++i) {
		if (table[i]) {
			fprintf(file, "%s%d", first ? "" : ",", i);
			first = false;
		}
	}
	fputc(']', file);
}

static void write_curses(FILE *file, const struct object *obj)
{
	int i;
	bool first = true;
	fputc('[', file);
	for (i = 1; obj->curses && i < z_info->curse_max; ++i) {
		const struct curse_data *curse = &obj->curses[i];
		if (curse->power) {
			fprintf(file, "%s[%d,%d,%d]", first ? "" : ",", i, curse->power, curse->timeout);
			first = false;
		}
	}
	fputc(']', file);
}

static void write_object(FILE *file, const struct object *obj)
{
	int i;
	if (!obj) {
		fputs("null", file);
		return;
	}
	fprintf(file, "{\"kind\":%u,\"ego\":%u,\"artifact\":%u,\"tval\":%d,\"sval\":%d,"
		"\"count\":%d,\"pval\":%d,\"weight\":%d,\"dd\":%d,\"ds\":%d,\"ac\":%d,"
		"\"to_a\":%d,\"to_h\":%d,\"to_d\":%d,\"timeout\":%d,\"activation\":%d,\"effect\":%d,"
		"\"time\":[%d,%d,%d,%d],\"modifiers\":[",
		(unsigned)obj->kind->kidx, obj->ego ? (unsigned)obj->ego->eidx : 0,
		obj->artifact ? (unsigned)obj->artifact->aidx : 0, obj->tval, obj->sval,
		obj->number, obj->pval, obj->weight, obj->dd, obj->ds, obj->ac, obj->to_a,
		obj->to_h, obj->to_d, obj->timeout, obj->activation ? obj->activation->index : 0,
		obj->effect ? obj->effect->index : 0, obj->time.base, obj->time.dice,
		obj->time.sides, obj->time.m_bonus);
	for (i = 0; i < OBJ_MOD_MAX; ++i) fprintf(file, "%s%d", i ? "," : "", obj->modifiers[i]);
	fputs("],\"elements\":[", file);
	for (i = 0; i < ELEM_MAX; ++i)
		fprintf(file, "%s[%d,%u]", i ? "," : "", obj->el_info[i].res_level,
			(unsigned)obj->el_info[i].flags);
	fputs("],\"flags\":", file);
	write_flag_ids(file, obj->flags);
	fputs(",\"brands\":", file);
	write_indices(file, obj->brands, z_info->brand_max);
	fputs(",\"slays\":", file);
	write_indices(file, obj->slays, z_info->slay_max);
	fputs(",\"curses\":", file);
	write_curses(file, obj);
	fputc('}', file);
}

/* The template sweep prepares one real object for each named kind, ego
 * (using its first eligible kind), and artifact in pinned table order. */
typedef bool (*template_probe)(struct capture *, const char *, int, struct object *);

static void unavailable_template(struct capture *capture, const char *source, int id)
{
	fprintf(record(capture), "\"source\":\"%s\",\"id\":%d,\"available\":false}", source, id);
}

static bool templates(struct capture *capture, template_probe probe)
{
	int i;
	for (i = 1; i < z_info->k_max; ++i) {
		struct object *obj;
		bool okay;
		if (!k_info[i].name) continue;
		obj = object_new();
		object_prep(obj, &k_info[i], 0, AVERAGE);
		okay = probe(capture, "kind", i, obj);
		object_free(obj);
		if (!okay) return false;
	}
	for (i = 1; i < z_info->e_max; ++i) {
		struct object *obj;
		bool okay;
		if (!e_info[i].name) continue;
		if (!e_info[i].poss_items) {
			unavailable_template(capture, "ego", i);
			continue;
		}
		obj = object_new();
		object_prep(obj, &k_info[e_info[i].poss_items->kidx], 0, AVERAGE);
		obj->ego = &e_info[i];
		ego_apply_magic(obj, obj->kind->level);
		okay = probe(capture, "ego", i, obj);
		object_free(obj);
		if (!okay) return false;
	}
	for (i = 1; i < z_info->a_max; ++i) {
		struct object *obj;
		bool okay;
		if (!a_info[i].name) continue;
		obj = object_new();
		okay = true;
		if (make_fake_artifact(obj, &a_info[i])) {
			okay = probe(capture, "artifact", i, obj);
		} else {
			unavailable_template(capture, "artifact", i);
		}
		object_free(obj);
		if (!okay) return false;
	}
	return true;
}

static bool made_objects(struct capture *capture, bool power)
{
	static const int depths[] = {0, 10, 35, 75};
	struct chunk level = {0};
	size_t i;
	int quality, attempt;
	seed_fixture();
	for (i = 0; i < N_ELEMENTS(depths); ++i) {
		level.depth = player->depth = depths[i];
		for (quality = 0; quality < 4; ++quality) {
			bool good = (quality & 1) != 0, great = (quality & 2) != 0;
			for (attempt = 0; attempt < 64; ++attempt) {
				int32_t value = 0;
				int tval = attempt % 8 == 0 ? TV_CHEST : 0;
				bool extra = attempt % 2 != 0;
				struct object *obj = make_object(&level, depths[i], good, great,
					extra, &value, tval);
				FILE *file = record(capture);
				fprintf(file, "\"source\":\"made\",\"depth\":%d,\"attempt\":%d,"
					"\"good\":%s,\"great\":%s,\"extra_roll\":%s,\"requested_tval\":%d,"
					"\"value\":%" PRId32 ",\"object\":", depths[i], attempt,
					boolean(good), boolean(great), boolean(extra), tval, value);
				write_object(file, obj);
				if (obj && power) fprintf(file, ",\"power\":%" PRId32,
					object_power(obj, false, NULL));
				fprintf(file, ",\"rng_index\":%" PRIu32 "}", state_i);
				if (obj) object_free(obj);
			}
		}
	}
	return true;
}

static bool capture_make(struct capture *capture)
{
	return made_objects(capture, false);
}

static bool template_power(struct capture *capture, const char *source, int id,
	struct object *obj)
{
	int32_t power = object_power(obj, false, NULL);
	int value = object_value_real(obj, 1);
	FILE *file = record(capture);
	fprintf(file, "\"source\":\"%s\",\"id\":%d,\"power\":%" PRId32 ",\"value\":%d,\"object\":",
		source, id, power, value);
	write_object(file, obj);
	fputc('}', file);
	return true;
}

static bool capture_power(struct capture *capture)
{
	return templates(capture, template_power) && made_objects(capture, true);
}

/* The knowledge fixtures model the known record explicitly: sensed, unaware,
 * aware, and fully known. They leave learning and pile placement to M5 tests. */
static void set_knowledge(struct object *obj, struct object *known, int state)
{
	*known = (struct object){0};
	if (state == 3) {
		*known = *obj;
		known->notice |= OBJ_NOTICE_ASSESSED;
	} else if (state > 0) {
		known->kind = obj->kind;
		known->tval = obj->tval;
		known->sval = obj->sval;
		known->number = obj->number;
	}
	obj->known = known;
	obj->kind->aware = state >= 2;
}

static bool template_flags(struct capture *capture, const char *source, int id,
	struct object *obj)
{
	struct object known;
	bitflag flags[OF_SIZE];
	int state;
	bool aware = obj->kind->aware;
	for (state = 0; state < 4; ++state) {
		FILE *file = record(capture);
		set_knowledge(obj, &known, state);
		fprintf(file, "\"source\":\"%s\",\"id\":%d,\"kind\":%u,\"knowledge\":%d,\"flags\":",
			source, id, (unsigned)obj->kind->kidx, state);
		object_flags(obj, flags);
		write_flag_ids(file, flags);
		fputs(",\"known_flags\":", file);
		object_flags_known(obj, flags);
		write_flag_ids(file, flags);
		fputs(",\"brands\":", file);
		write_indices(file, obj->brands, z_info->brand_max);
		fputs(",\"known_brands\":", file);
		write_indices(file, known.brands, z_info->brand_max);
		fputs(",\"slays\":", file);
		write_indices(file, obj->slays, z_info->slay_max);
		fputs(",\"known_slays\":", file);
		write_indices(file, known.slays, z_info->slay_max);
		fputc('}', file);
	}
	obj->kind->aware = aware;
	obj->known = NULL;
	return true;
}

static bool capture_flags(struct capture *capture)
{
	return templates(capture, template_flags);
}

static bool description(struct capture *capture, const char *source, int id,
	const struct object *obj, int state, uint32_t mode)
{
	char text[1024] = {0};
	unsigned char digest[EVP_MAX_MD_SIZE];
	unsigned length;
	size_t bytes = object_desc(text, sizeof(text), obj, mode, player);
	FILE *file;
	if (bytes != strlen(text)) {
		fprintf(stderr, "object capture: %s %d state %d mode %" PRIu32
			" reported %zu bytes for a %zu-byte description\n",
			source, id, state, mode, bytes, strlen(text));
		return false;
	}
	if (EVP_Digest(text, bytes, digest, &length, EVP_sha256(), NULL) != 1)
		return false;
	file = record(capture);
	fprintf(file, "\"source\":\"%s\",\"id\":%d,\"kind\":%u,\"knowledge\":%d,"
		"\"count\":%u,\"pval\":%d,\"mode\":%" PRIu32 ",", source, id,
		(unsigned)obj->kind->kidx, state, (unsigned)obj->number, obj->pval, mode);
	write_digest(file, digest, length, bytes);
	fputc('}', file);
	return true;
}

static bool template_desc(struct capture *capture, const char *source, int id,
	struct object *obj)
{
	static const uint32_t modes[] = {ODESC_BASE, ODESC_PREFIX, ODESC_COMBAT,
		ODESC_EXTRA, ODESC_PREFIX | ODESC_FULL, ODESC_STORE | ODESC_FULL,
		ODESC_SPOIL | ODESC_FULL, ODESC_TERSE | ODESC_PREFIX, ODESC_PLURAL,
		ODESC_SINGULAR, ODESC_CAPITAL | ODESC_PREFIX, ODESC_NOEGO,
		ODESC_PREFIX | ODESC_ALTNUM | (UINT32_C(7) << 16)};
	static const int chest_values[] = {0, 1, 2, 6, -1, -2};
	struct object known;
	int state, count;
	size_t i;
	bool aware = obj->kind->aware;
	for (state = 0; state < 4; ++state) {
		for (count = 0; count <= 2; ++count) {
			obj->number = count;
			set_knowledge(obj, &known, state);
			for (i = 0; i < N_ELEMENTS(modes); ++i)
				if (!description(capture, source, id, obj, state, modes[i])) return false;
		}
		if (tval_is_chest(obj)) {
			int16_t saved_pval = obj->pval;
			obj->number = 1;
			for (i = 0; i < N_ELEMENTS(chest_values); ++i) {
				obj->pval = chest_values[i];
				set_knowledge(obj, &known, state);
				if (!description(capture, "chest", id, obj, state,
					ODESC_PREFIX | ODESC_FULL)) return false;
			}
			obj->pval = saved_pval;
		}
	}
	obj->kind->aware = aware;
	obj->known = NULL;
	return true;
}

static void setup_flavors(void)
{
	seed_flavor = FLAVOR_SEED;
	flavor_init();
}

static bool capture_desc(struct capture *capture)
{
	setup_flavors();
	player->obj_k->dd = player->obj_k->ds = player->obj_k->ac = 1;
	player->obj_k->to_h = player->obj_k->to_d = player->obj_k->to_a = 1;
	return templates(capture, template_desc);
}

static bool capture_curse(struct capture *capture)
{
	static const int16_t weights[] = {0, 1, 100, 32767};
	int first, second;
	for (first = 1; first < z_info->curse_max; ++first) {
		struct object *foiled = object_new();
		FILE *file;
		bool accepted;
		size_t i;
		of_copy(foiled->flags, curses[first].conflict_flags);
		accepted = append_object_curse(foiled, first, 20);
		file = record(capture);
		fprintf(file, "\"operation\":\"properties\",\"curse\":%d,\"lookup\":%d,"
			"\"accepted_with_conflict_flags\":%s,\"weights\":[", first,
			lookup_curse(curses[first].name), boolean(accepted));
		for (i = 0; i < N_ELEMENTS(weights); ++i)
			fprintf(file, "%s[%d,%d]", i ? "," : "", weights[i],
				modify_weight_for_curse(first, weights[i]));
		fputs("]}", file);
		object_free(foiled);
		for (second = 1; second < z_info->curse_max; ++second) {
			struct object *obj = object_new(), *copied = object_new();
			struct artifact art = {0};
			bool initial = append_object_curse(obj, first, 20);
			bool added = append_object_curse(obj, second, 30);
			bool lower = append_object_curse(obj, first, 10);
			bool art_initial = append_artifact_curse(&art, first, 20);
			bool art_added = append_artifact_curse(&art, second, 30);
			bool removed;
			copy_curses(copied, art.curses);
			file = record(capture);
			fprintf(file, "\"operation\":\"pair\",\"first\":%d,\"second\":%d,"
				"\"initial\":%s,\"added\":%s,\"lower\":%s,\"artifact_initial\":%s,"
				"\"artifact_added\":%s,\"equal_to_artifact_copy\":%s,\"object\":",
				first, second, boolean(initial), boolean(added), boolean(lower),
				boolean(art_initial), boolean(art_added), boolean(curses_are_equal(obj, copied)));
			write_curses(file, obj);
			fputs(",\"artifact_copy\":", file);
			write_curses(file, copied);
			removed = obj->curses && remove_object_curse(obj, first, false);
			fprintf(file, ",\"removed_first\":%s,\"remaining\":", boolean(removed));
			write_curses(file, obj);
			fputc('}', file);
			mem_free(art.curses);
			object_free(obj);
			object_free(copied);
		}
	}
	return true;
}

static bool capture_randart(struct capture *capture)
{
	static const uint32_t seeds[] = {1, UINT32_C(0x5a17)};
	size_t seed;
	for (seed = 0; seed < N_ELEMENTS(seeds); ++seed) {
		int i;
		if (seed) {
			cleanup_parser(&artifact_parser);
			if (run_parser(&artifact_parser)) return false;
		}
		do_randart(seeds[seed], true);
		if (!hash_file(capture, "randart.txt", "randart.txt", seeds[seed])) return false;
		for (i = 1; i < z_info->a_max; ++i) {
			const struct artifact *art = &a_info[i];
			struct object *obj;
			FILE *file;
			if (!art->name) continue;
			obj = object_new();
			if (!make_fake_artifact(obj, art)) {
				object_free(obj);
				return false;
			}
			file = record(capture);
			fprintf(file, "\"seed\":%" PRIu32 ",\"id\":%d,\"depth\":%d,\"rarity\":%d,"
				"\"min_depth\":%d,\"max_depth\":%d,\"cost\":%d,\"object\":",
				seeds[seed], i, art->level, art->alloc_prob, art->alloc_min, art->alloc_max, art->cost);
			write_object(file, obj);
			fputc('}', file);
			object_free(obj);
		}
	}
	return true;
}

static void write_egos(ang_file *file)
{
	int i;
	for (i = 1; i < z_info->e_max; ++i) {
		textblock *text;
		if (!e_info[i].name) continue;
		file_putf(file, "[%d]\n", i);
		text = object_info_ego(&e_info[i]);
		textblock_to_file(text, file, 0, 80);
		textblock_free(text);
	}
}

static bool hash_spoiler(struct capture *capture, const char *name, text_writer writer)
{
	char path[1024];
	ang_file *file;
	path_build(path, sizeof(path), ANGBAND_DIR_USER, name);
	file = file_open(path, MODE_WRITE, FTYPE_TEXT);
	if (!file) return false;
	writer(file);
	return file_close(file) && hash_file(capture, name, name, 0);
}

static bool capture_spoilers(struct capture *capture)
{
	bool okay;
	setup_flavors();
	flavor_set_all_aware();
	seed_randart = 0;
	spoil_obj_desc("objects.txt");
	if (!hash_file(capture, "objects.txt", "objects.txt", 0)) return false;
	spoil_artifact("artifacts.txt");
	if (!hash_file(capture, "artifacts.txt", "artifacts.txt", 0)) return false;
	if (!hash_spoiler(capture, "egos.txt", write_egos)) return false;
	textui_prefs_init();
	okay = hash_spoiler(capture, "flavors.prf", dump_flavors)
		&& hash_spoiler(capture, "terrain.prf", dump_features);
	textui_prefs_free();
	return okay;
}

typedef bool (*capture_fn)(struct capture *);

static capture_fn find_capture(const char *command)
{
	static const struct { const char *name; capture_fn run; } commands[] = {
		{"vec-make", capture_make}, {"vec-objdesc", capture_desc},
		{"vec-flags", capture_flags}, {"vec-power", capture_power},
		{"vec-randart", capture_randart}, {"vec-curse", capture_curse},
		{"vec-spoilers", capture_spoilers},
	};
	size_t i;
	for (i = 0; i < N_ELEMENTS(commands); ++i)
		if (streq(command, commands[i].name)) return commands[i].run;
	return NULL;
}

bool oracle_vec_obj_supported(const char *command)
{
	return find_capture(command) != NULL;
}

bool oracle_vec_obj(const char *command, const char *output_directory)
{
	struct capture capture = {0};
	char path[1024], identity_path[1024];
	FILE *identity;
	capture_fn run = find_capture(command);
	struct player_class *fixture_class;
	bool okay;

	if (!run || !player || !z_info || character_dungeon) return false;
	for (fixture_class = classes; fixture_class; fixture_class = fixture_class->next)
		if (streq(fixture_class->name, "Warrior")) break;
	if (!fixture_class) return false;
	if (snprintf(path, sizeof(path), "%s/%s.json", output_directory, command)
		>= (int)sizeof(path)) return false;
	if (snprintf(identity_path, sizeof(identity_path), "%s/BUILD_ID", output_directory)
		>= (int)sizeof(identity_path)) return false;
	identity = fopen(identity_path, "r");
	if (!identity) return false;
	capture.file = fopen(path, "wbx");
	if (!capture.file) {
		fclose(identity);
		return false;
	}
	fputs("{\n  \"format\":\"angband-rs/vector@1\",\n  \"name\":", capture.file);
	json_string(capture.file, command);
	fputs(",\n  \"build\":{", capture.file);
	okay = write_build_id(capture.file, identity);
	if (fclose(identity)) okay = false;
	if (okay) {
		player->class = fixture_class;
		seed_fixture();
		fprintf(capture.file, "\n  },\n  \"fixture\":{\"boundary\":\"after-init\","
			"\"class\":\"Warrior\",\"rng_seed\":%" PRIu32 ",\"flavor_seed\":%" PRIu32 "},"
			"\n  \"cases\":[", FIXTURE_SEED, FLAVOR_SEED);
		okay = run(&capture) && capture.cases > 0;
		fputs("\n  ]\n}\n", capture.file);
	}
	if (ferror(capture.file)) okay = false;
	if (fclose(capture.file)) okay = false;
	if (!okay) remove(path);
	return okay;
}
