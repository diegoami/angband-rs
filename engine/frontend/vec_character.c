/* After-init capture envelope shared by the character and monster probes. */
#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "vec_character.h"

#include <inttypes.h>

const uint32_t character_seeds[CHARACTER_SEED_COUNT] = {
	UINT32_C(1), UINT32_C(17), UINT32_C(101), UINT32_C(314159), UINT32_C(0x5a17)
};

FILE *character_case(struct character_capture *capture)
{
	size_t index = capture->cases++;
	fprintf(capture->file, "%s\n    {\"name\":\"case-%zu\",",
		index ? "," : "", index);
	return capture->file;
}

void character_write_ints(FILE *file, const int *values, size_t count)
{
	size_t index;
	fputc('[', file);
	for (index = 0; index < count; ++index)
		fprintf(file, "%s%d", index ? "," : "", values[index]);
	fputc(']', file);
}

void character_seed(uint32_t seed)
{
	state_i = 0;
	Rand_value = seed;
	Rand_state_init(seed);
	Rand_quick = false;
}

void character_write_rng(FILE *file)
{
	size_t index;
	fprintf(file, "{\"quick\":%s,\"value\":%" PRIu32 ",\"index\":%" PRIu32
		",\"state\":[", Rand_quick ? "true" : "false", Rand_value, state_i);
	for (index = 0; index < RAND_DEG; ++index)
		fprintf(file, "%s%" PRIu32, index ? "," : "", STATE[index]);
	fputs("]}", file);
}

static void write_json_string(FILE *file, const char *value)
{
	const unsigned char *p = (const unsigned char *)value;
	fputc('"', file);
	for (; *p; ++p) {
		if (*p < 0x20) {
			fprintf(file, "\\u%04x", (unsigned)*p);
		} else {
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
		if (!equals || equals == line || (!strchr(line, '\n') && !feof(identity)))
			return false;
		line[strcspn(line, "\r\n")] = '\0';
		*equals++ = '\0';
		fprintf(file, "%s\n    ", first ? "" : ",");
		write_json_string(file, line);
		fputs(": ", file);
		write_json_string(file, equals);
		first = false;
	}
	return !first && !ferror(identity);
}

typedef bool (*character_probe)(struct character_capture *);

static character_probe find_probe(const char *command)
{
	static const struct {
		const char *name;
		character_probe capture;
	} probes[] = {
		{"vec-state", capture_character_state},
		{"vec-monmake", capture_monster_make},
		{"vec-monutil", capture_monster_queries},
		{"vec-mondesc", capture_monster_presentation}
	};
	size_t index;

	for (index = 0; index < N_ELEMENTS(probes); ++index)
		if (streq(command, probes[index].name)) return probes[index].capture;
	return NULL;
}

bool oracle_vec_character_supported(const char *command)
{
	return find_probe(command) != NULL;
}

bool oracle_vec_character(const char *command, const char *output_directory)
{
	struct character_capture capture = {0};
	char path[1024], identity_path[1024];
	FILE *identity;
	character_probe run = find_probe(command);
	size_t index;
	bool okay;

	if (!run || !player || !z_info || character_dungeon) return false;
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
	write_json_string(capture.file, command);
	fputs(",\n  \"build\":{", capture.file);
	okay = write_build_id(capture.file, identity);
	if (fclose(identity)) okay = false;
	if (okay) {
		fputs("\n  },\n  \"fixture\":{\"boundary\":\"after-init\",\"seeds\":[", capture.file);
		for (index = 0; index < CHARACTER_SEED_COUNT; ++index)
			fprintf(capture.file, "%s%" PRIu32, index ? "," : "", character_seeds[index]);
		fputs("]},\n  \"cases\":[", capture.file);
		okay = run(&capture) && capture.cases > 0;
		fputs("\n  ]\n}\n", capture.file);
	}
	if (ferror(capture.file)) okay = false;
	if (fclose(capture.file)) okay = false;
	if (!okay) remove(path);
	return okay;
}
