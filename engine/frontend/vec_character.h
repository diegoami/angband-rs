/* Reproducible numeric character and monster probes for the pinned C oracle. */
#ifndef ANGBAND_VEC_CHARACTER_H
#define ANGBAND_VEC_CHARACTER_H

#include "h-basic.h"

struct character_capture {
	FILE *file;
	size_t cases;
};

enum { CHARACTER_SEED_COUNT = 5 };
extern const uint32_t character_seeds[CHARACTER_SEED_COUNT];

FILE *character_case(struct character_capture *capture);
void character_write_ints(FILE *file, const int *values, size_t count);
void character_seed(uint32_t seed);
void character_write_rng(FILE *file);

bool capture_character_state(struct character_capture *capture);
bool capture_monster_make(struct character_capture *capture);
bool capture_monster_queries(struct character_capture *capture);
bool capture_monster_presentation(struct character_capture *capture);

bool oracle_vec_character_supported(const char *command);
bool oracle_vec_character(const char *command, const char *output_directory);

#endif
