/* Deterministic capture of the oracle's initialized static data. */
#ifndef INCLUDED_ORACLE_DUMP_DATA_H
#define INCLUDED_ORACLE_DUMP_DATA_H

#include "h-basic.h"

/*
 * Write <output_directory>/data-<boundary>.jsonl, refusing to replace an
 * existing file.  boundary is "after-store-init" or "after-init".
 */
bool oracle_dump_data(const char *boundary, const char *output_directory);

#endif /* INCLUDED_ORACLE_DUMP_DATA_H */
