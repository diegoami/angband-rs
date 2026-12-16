/* Z-layer deterministic vector capture (T1.6). */
#ifndef ANGBAND_VEC_Z_H
#define ANGBAND_VEC_Z_H

#include "h-basic.h"

bool oracle_vec_z_supported(const char *command);
bool oracle_vec_z(const char *command, const char *output_directory);

#endif
