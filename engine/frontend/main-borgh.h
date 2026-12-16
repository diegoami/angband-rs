/*
 * Compatibility declarations for the inherited BORG_HARNESS observation
 * patches.  No Borg is built or called by the oracle frontend.
 *
 * Adapted from borg-reborn-rs at 5adfae90569b0194e9d7deb7383441fabf2bef6a.
 */
#ifndef INCLUDED_MAIN_BORGH_H
#define INCLUDED_MAIN_BORGH_H

#ifdef BORG_HARNESS

#include "h-basic.h"
#include "ui-event.h"

extern bool borgh_seed_set;
extern uint32_t borgh_seed;
extern void (*borgh_key_hook)(struct keypress k);
extern void (*borgh_message_hook)(const char *str, uint16_t type);
extern void (*borgh_command_hook)(void);
extern void (*borgh_turn_hook)(void);

/* Names used by the inherited adapter interface.  The oracle implementations
 * deliberately do not record Borg settings or decisions. */
extern void borgh_setting(int index, const char *name, int value);
extern void borgh_decision(uint32_t rng);
extern void borgh_rng(uint32_t rng);
extern bool borgh_synthetic_start(void);
extern void borgh_generate_start(void);

#endif /* BORG_HARNESS */

#endif /* INCLUDED_MAIN_BORGH_H */
