/* Capture object test results from the pinned C oracle. */
#ifndef ANGBAND_VEC_OBJ_H
#define ANGBAND_VEC_OBJ_H

#include "h-basic.h"

bool oracle_vec_obj_supported(const char *command);
bool oracle_vec_obj(const char *command, const char *output_directory);

#endif
