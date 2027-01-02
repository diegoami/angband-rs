/* Capture numeric player generation and derived state without running the UI. */
#include "angband.h"
#include "init.h"
#include "obj-gear.h"
#include "obj-tval.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "player-timed.h"
#include "player.h"
#include "vec_character.h"

#include <inttypes.h>

static void fixture_body(struct player *actor)
{
	const struct player_body *body = &bodies[actor->race->body];
	int index;

	actor->body.name = string_make(body->name);
	actor->body.count = body->count;
	actor->body.slots = mem_zalloc(body->count * sizeof(*actor->body.slots));
	for (index = 0; index < body->count; ++index) {
		actor->body.slots[index].type = body->slots[index].type;
		actor->body.slots[index].name = string_make(body->slots[index].name);
	}
}

static void write_state(FILE *file, int level, int weight)
{
	struct player_state state = {0};
	int chances[DIGGING_MAX];
	int combat[4];

	player->max_lev = player->lev = level;
	player->upkeep->total_weight = weight;
	calc_bonuses(player, &state, false, false);
	calc_digging_chances(&state, chances);

	fprintf(file, "{\"level\":%d,\"weight\":%d,\"speed\":%d,"
		"\"blows\":%d,\"shots\":%d,\"moves\":%d,\"light\":%d,"
		"\"infravision\":%d,\"heavy_wield\":%s,\"combat\":",
		level, weight, state.speed, state.num_blows, state.num_shots,
		state.num_moves, state.cur_light, state.see_infra,
		state.heavy_wield ? "true" : "false");
	combat[0] = state.ac;
	combat[1] = state.to_a;
	combat[2] = state.to_h;
	combat[3] = state.to_d;
	character_write_ints(file, combat, N_ELEMENTS(combat));
	fputs(",\"stat_add\":", file);
	character_write_ints(file, state.stat_add, STAT_MAX);
	fputs(",\"stat_use\":", file);
	character_write_ints(file, state.stat_use, STAT_MAX);
	fputs(",\"stat_index\":", file);
	character_write_ints(file, state.stat_ind, STAT_MAX);
	fputs(",\"skills\":", file);
	character_write_ints(file, state.skills, SKILL_MAX);
	fputs(",\"digging_chances\":", file);
	character_write_ints(file, chances, DIGGING_MAX);
	fputc('}', file);
}

static bool capture_profile(struct character_capture *capture, uint32_t seed,
	const struct player_race *race, const struct player_class *class,
	struct object_kind *weapon_kind)
{
	static const int base_stats[STAT_MAX] = {18, 12, 14, 16, 15};
	struct object weapon = {0}, known_weapon = {0};
	FILE *file;
	int index, slot;

	player_init(player);
	character_seed(seed);
	/* Isolate numeric generation from the narrative history RNG draws. */
	player_generate(player, race, class, true);
	fixture_body(player);
	slot = slot_by_name(player, "weapon");
	if (slot < 0 || slot >= player->body.count) return false;
	for (index = 0; index < STAT_MAX; ++index) {
		player->stat_cur[index] = base_stats[index];
		player->stat_max[index] = base_stats[index];
	}

	file = character_case(capture);
	fprintf(file, "\"seed\":%" PRIu32 ",\"race_id\":%u,\"class_id\":%u,"
		"\"generation\":{\"level\":%d,\"age\":%d,\"height\":%d,\"weight\":%d,"
		"\"experience_factor\":%d,\"hit_die\":%d,\"max_hp\":%d,\"food\":%d},"
		"\"base_stats\":", seed, race->ridx, class->cidx, player->lev,
		player->age, player->ht, player->wt, player->expfact, player->hitdie, player->mhp,
		player->timed[TMD_FOOD]);
	character_write_ints(file, base_stats, STAT_MAX);
	fputs(",\"rng_after_generation\":", file);
	character_write_rng(file);

	fputs(",\"states\":[", file);
	write_state(file, 1, 0);
	/* Explicit synthetic equipment attributes, independent of kind dice or
	 * native starting gear. Both stages use the same fixed base stats. */
	weapon.kind = weapon_kind;
	weapon.tval = weapon_kind->tval;
	weapon.sval = weapon_kind->sval;
	weapon.number = 1;
	weapon.weight = 120;
	weapon.dd = 1;
	weapon.ds = 6;
	weapon.to_h = 4;
	weapon.to_d = 6;
	weapon.modifiers[OBJ_MOD_STR] = 1;
	weapon.modifiers[OBJ_MOD_TUNNEL] = 1;
	known_weapon = weapon;
	weapon.known = &known_weapon;
	player->body.slots[slot].obj = &weapon;
	fputc(',', file);
	write_state(file, 5, weapon.weight);
	player->body.slots[slot].obj = NULL;
	fputs("]}", file);
	return true;
}

bool capture_character_state(struct character_capture *capture)
{
	struct object_kind *weapon_kind = NULL;
	size_t seed;
	int index;

	for (index = 1; index < z_info->k_max; ++index) {
		if (k_info[index].name && k_info[index].tval == TV_SWORD) {
			weapon_kind = &k_info[index];
			break;
		}
	}
	if (!weapon_kind || !races || !classes) return false;

	for (seed = 0; seed < CHARACTER_SEED_COUNT; ++seed) {
		const struct player_race *race;
		for (race = races; race; race = race->next) {
			const struct player_class *class;
			for (class = classes; class; class = class->next) {
				if (!capture_profile(capture, character_seeds[seed], race, class,
						weapon_kind)) return false;
			}
		}
	}
	return true;
}
