/* Data-layer vector capture (T3.1). */
#ifndef ANGBAND_VEC_DATA_H
#define ANGBAND_VEC_DATA_H

#include "h-basic.h"

bool oracle_vec_data_supported(const char *command);
bool oracle_vec_data(const char *command, const char *output_directory);

#endif
