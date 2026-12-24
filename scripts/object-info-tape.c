/* Included in a scratch copy of the upstream object/info test after its headers. */
#include <inttypes.h>
#include "z-rand.h"

static FILE *tape;
static bool replay_samples;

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
	if (fclose(tape) != 0) {
		tape_failure("cannot close tape");
	}
}

static void open_tape(void)
{
	const char *mode = getenv("ANGBAND_OBJECT_INFO_TAPE_MODE");
	const char *path = getenv("ANGBAND_OBJECT_INFO_TAPE");
	if (!mode || !path || (strcmp(mode, "record") && strcmp(mode, "replay"))) {
		tape_failure("expected a tape path and record or replay mode");
	}
	replay_samples = !strcmp(mode, "replay");
	tape = fopen(path, replay_samples ? "r" : "wx");
	if (!tape || atexit(close_tape)) {
		tape_failure("cannot open tape");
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

static void check_prediction(const char *function, int line, int prediction)
{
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
