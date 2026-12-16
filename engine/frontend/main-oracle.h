/* Oracle frontend entry points and initialization-boundary hook. */
#ifndef INCLUDED_MAIN_ORACLE_H
#define INCLUDED_MAIN_ORACLE_H

#include "h-basic.h"

#ifdef USE_ORACLE

extern const char help_oracle[];
errr init_oracle(int argc, char *argv[]);

/* init.c calls this immediately after store_module.init. */
void oracle_after_store_init(void);

#endif /* USE_ORACLE */

#endif /* INCLUDED_MAIN_ORACLE_H */
