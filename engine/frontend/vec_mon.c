/* Synthetic monster probes. Record gameplay numbers, never lore prose. */
#include "angband.h"
#include "cave.h"
#include "init.h"
#include "mon-desc.h"
#include "mon-lore.h"
#include "mon-make.h"
#include "mon-predicate.h"
#include "mon-timed.h"
#include "player.h"
#include "vec_character.h"

#include <ctype.h>
#include <inttypes.h>
#include <wchar.h>

enum { MON_FIXTURE_SIDE = 11 };

static void make_floor(struct chunk *chunk)
{
	int x, y;
	for (y = 0; y < MON_FIXTURE_SIDE; ++y) {
		for (x = 0; x < MON_FIXTURE_SIDE; ++x) {
			bool edge = x == 0 || y == 0 ||
				x == MON_FIXTURE_SIDE - 1 || y == MON_FIXTURE_SIDE - 1;
			square_set_feat(chunk, loc(x, y), edge ? FEAT_PERM : FEAT_FLOOR);
		}
	}
}

static bool capture_placement(struct character_capture *capture, uint32_t seed,
	int depth, bool sleep)
{
	struct chunk *saved_cave = cave;
	struct chunk *saved_known = player->cave;
	struct loc saved_grid = player->grid;
	int saved_depth = player->depth;
	const struct loc target = {MON_FIXTURE_SIDE / 2, MON_FIXTURE_SIDE / 2};
	struct monster *leader;
	FILE *file;
	int index;
	bool placed, first = true, okay;

	cave = cave_new(MON_FIXTURE_SIDE, MON_FIXTURE_SIDE);
	player->cave = cave_new(MON_FIXTURE_SIDE, MON_FIXTURE_SIDE);
	player->depth = cave->depth = player->cave->depth = depth;
	player->grid = loc(1, 1);
	make_floor(cave);
	make_floor(player->cave);
	character_seed(seed);
	get_mon_num_prep(NULL);
	/* Use the public selector and placement code, including groups. With
	 * origin zero this does not add object drops or mimicked objects. */
	placed = pick_and_place_monster(cave, target, depth, sleep, true, 0);
	leader = square_monster(cave, target);
	okay = (leader != NULL) == placed;
	file = character_case(capture);
	fprintf(file, "\"seed\":%" PRIu32 ",\"depth\":%d,\"sleep_requested\":%s,"
		"\"placed\":%s,\"rating\":%" PRIu32 ",\"members\":[",
		seed, depth, sleep ? "true" : "false", placed ? "true" : "false", cave->mon_rating);
	for (index = 1; index < cave_monster_max(cave); ++index) {
		struct monster *mon = cave_monster(cave, index);
		if (!mon || !mon->race) continue;
		fprintf(file, "%s{\"slot\":%d,\"race_id\":%u,\"race_depth\":%d,"
			"\"grid\":[%d,%d],\"health\":%d,\"max_hp\":%d,\"sleep\":%d,"
			"\"speed\":%d,\"energy\":%d,\"group\":%d,\"role\":%d}",
			first ? "" : ",", index, mon->race->ridx, mon->race->level,
			mon->grid.x, mon->grid.y, mon->hp, mon->maxhp, mon->m_timed[MON_TMD_SLEEP],
			mon->mspeed, mon->energy, mon->group_info[PRIMARY_GROUP].index,
			mon->group_info[PRIMARY_GROUP].role);
		first = false;
	}
	fputs("],\"rng\":", file);
	character_write_rng(file);
	fputc('}', file);

	wipe_mon_list(cave, player);
	cave_free(cave);
	cave_free(player->cave);
	cave = saved_cave;
	player->cave = saved_known;
	player->grid = saved_grid;
	player->depth = saved_depth;
	return okay;
}

bool capture_monster_make(struct character_capture *capture)
{
	static const int depths[] = {0, 5, 20, 45};
	size_t seed, depth;
	for (seed = 0; seed < CHARACTER_SEED_COUNT; ++seed) {
		for (depth = 0; depth < N_ELEMENTS(depths); ++depth) {
			if (!capture_placement(capture, character_seeds[seed], depths[depth], false)
				|| !capture_placement(capture, character_seeds[seed], depths[depth], true))
				return false;
		}
	}
	return true;
}

bool capture_monster_queries(struct character_capture *capture)
{
	static const int flags[] = {RF_UNDEAD, RF_NONLIVING, RF_INVISIBLE, RF_PASS_WALL, RF_UNIQUE};
	unsigned mask;

	for (mask = 0; mask < (1U << N_ELEMENTS(flags)); ++mask) {
		struct monster_race race = {0};
		struct monster mon = {.race = &race};
		FILE *file;
		size_t index;
		int values[8];

		for (index = 0; index < N_ELEMENTS(flags); ++index)
			if (mask & (1U << index)) rf_on(race.flags, flags[index]);
		if (mask & 1U) mflag_on(mon.mflag, MFLAG_VISIBLE);
		if (mask & 2U) mflag_on(mon.mflag, MFLAG_CAMOUFLAGE);
		values[0] = monster_is_undead(&mon);
		values[1] = monster_is_nonliving(&mon);
		values[2] = monster_is_living(&mon);
		values[3] = monster_is_invisible(&mon);
		values[4] = monster_passes_walls(&mon);
		values[5] = monster_is_unique(&mon);
		values[6] = monster_is_visible(&mon);
		values[7] = monster_is_obvious(&mon);

		file = character_case(capture);
		fprintf(file, "\"input_mask\":%u,\"predicates\":", mask);
		character_write_ints(file, values, N_ELEMENTS(values));
		fputc('}', file);
	}
	return true;
}

bool capture_monster_presentation(struct character_capture *capture)
{
	static const int modes[] = {
		MDESC_DEFAULT, MDESC_OBJE, MDESC_POSS, MDESC_IND_VIS, MDESC_PRO_VIS,
		MDESC_HIDE, MDESC_SHOW, MDESC_CAPITAL, MDESC_COMMA, MDESC_STANDARD
	};
	struct monster_race race = {
		.name = "unit, fixture",
		.text = "Synthetic field note."
	};
	struct monster mon = {.race = &race};
	textblock *lore = textblock_new();
	const wchar_t *lore_text;
	size_t visible, mode;

	lore_append_flavor(lore, &race);
	lore_text = textblock_text(lore);
	for (visible = 0; visible < 2; ++visible) {
		if (visible) mflag_on(mon.mflag, MFLAG_VISIBLE);
		for (mode = 0; mode < N_ELEMENTS(modes); ++mode) {
			char text[80];
			size_t length;
			FILE *file = character_case(capture);
			monster_desc(text, sizeof(text), &mon, modes[mode]);
			length = strlen(text);
			fprintf(file, "\"visible\":%s,\"mode\":%d,\"description_bytes\":%zu,"
				"\"includes_fixture_name\":%s,\"starts_uppercase\":%s,"
				"\"ends_comma\":%s,\"lore_chars\":%zu,\"includes_fixture_lore\":%s}",
				visible ? "true" : "false", modes[mode], length,
				strstr(text, "fixture") ? "true" : "false",
				isupper((unsigned char)text[0]) ? "true" : "false",
				length && text[length - 1] == ',' ? "true" : "false",
				wcslen(lore_text),
				wcsstr(lore_text, L"Synthetic field note.") ? "true" : "false");
		}
	}
	textblock_free(lore);
	return true;
}
