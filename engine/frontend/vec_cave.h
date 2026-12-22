/* Capture cave test results from the pinned C oracle. */
#ifndef ANGBAND_VEC_CAVE_H
#define ANGBAND_VEC_CAVE_H

#include "h-basic.h"

bool oracle_vec_cave_supported(const char *command);
bool oracle_vec_cave(const char *command, const char *output_directory);

#endif
