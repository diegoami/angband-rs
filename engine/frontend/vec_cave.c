/* T4.1: original fixtures and serialization for existing cave APIs. */
#include "vec_cave.h"

#include "cave.h"
#include "cmd-core.h"
#include "game-world.h"
#include "init.h"
#include "option.h"
#include "player.h"
#include "player-path.h"
#include "player-timed.h"
#include "trap.h"
#include "z-rand.h"
#include "z-virt.h"

#include <inttypes.h>
#include <stdio.h>
#include <string.h>

static const char *const room_map[] = {
	"XXXXXXXXXXXXXXXXX",
	"Xlll#ddd#dddddddX",
	"Xlll+ddd/dddddddX",
	"Xlll#dd,#dd>ddddX",
	"X<dd#ddd#ddrddddX",
	"X#####.##ddbddddX",
	"X......##dddddddX",
	"X########dddddddX",
	"XXXXXXXXXXXXXXXXX",
};

enum {
	ROOM_ROWS = N_ELEMENTS(room_map),
	GALLERY_ROW = ROOM_ROWS,
	HEIGHT = GALLERY_ROW + 2,
	WIDTH = FEAT_MAX + 2
};

static const struct {
	struct loc grid;
	int light;
	bool yellow;
} walk[] = {
	{{2, 2}, 2, false}, {{3, 2}, 2, false}, {{4, 2}, 2, false},
	{{5, 2}, 2, false}, {{7, 2}, 2, false}, {{8, 2}, 2, false},
	{{10, 2}, 3, true}, {{13, 3}, 2, true}, {{13, 3}, 0, true},
	{{2, 2}, 0, false},
};

enum {
	PLAYER_DEPTH = 1,
	PLAYER_LIGHT = 2,
	PLAYER_DIGGING = 50,
	PLAYER_DISARM = 50
};

static const struct {
	char glyph;
	int feature;
	bool room;
	bool glow;
} legend[] = {
	{'X', FEAT_PERM, false, false},
	{'#', FEAT_GRANITE, false, false},
	{'.', FEAT_FLOOR, false, false},
	{'d', FEAT_FLOOR, true, false},
	{'l', FEAT_FLOOR, true, true},
	{'+', FEAT_CLOSED, false, false},
	{'/', FEAT_OPEN, false, false},
	{'b', FEAT_BROKEN, false, false},
	{',', FEAT_PASS_RUBBLE, false, false},
	{'r', FEAT_RUBBLE, false, false},
	{'<', FEAT_LESS, false, false},
	{'>', FEAT_MORE, false, false},
};

static const struct {
	struct loc grid;
	const char *kind;
	uint8_t power;
	uint8_t timeout;
	bool visible;
} fixture_traps[] = {
	{{4, 2}, "door lock", 3, 0, false},
	{{6, 3}, "pit", 5, 0, false},
	{{10, 3}, "pit", 5, 0, true},
	{{10, 4}, "pit", 5, 6, true},
	{{13, 5}, "glyph of warding", 0, 0, true},
	{{14, 5}, "decoy", 0, 0, true},
	{{15, 5}, "web", 0, 0, true},
};

static const struct {
	struct loc grid;
	int flag;
	const char *name;
} fixture_flags[] = {
	{{2, 2}, SQUARE_MARK, "MARK"},
	{{2, 3}, SQUARE_DTRAP, "DTRAP"},
	{{3, 3}, SQUARE_DTRAP, "DTRAP"},
	{{9, 3}, SQUARE_VAULT, "VAULT"},
	{{9, 4}, SQUARE_MON_RESTRICT, "MON_RESTRICT"},
	{{11, 4}, SQUARE_NO_MAP, "NO_MAP"},
	{{13, 4}, SQUARE_NO_ESP, "NO_ESP"},
	{{14, 4}, SQUARE_NO_TELEPORT, "NO_TELEPORT"},
	{{15, 4}, SQUARE_NO_STAIRS, "NO_STAIRS"},
	{{2, 4}, SQUARE_PROJECT, "PROJECT"},
	{{4, 1}, SQUARE_WALL_INNER, "WALL_INNER"},
	{{4, 3}, SQUARE_WALL_OUTER, "WALL_OUTER"},
	{{4, 4}, SQUARE_WALL_SOLID, "WALL_SOLID"},
};

static const struct {
	const char *name;
	struct loc from;
	struct loc to;
} pairs[] = {
	{"same-grid", {2, 2}, {2, 2}},
	{"closed-entrance", {2, 2}, {7, 2}},
	{"reverse-entrance", {7, 2}, {2, 2}},
	{"open-entrance", {7, 2}, {10, 2}},
	{"diagonal-corner", {3, 3}, {5, 1}},
	{"out-of-line", {2, 6}, {13, 3}},
	{"westward", {13, 3}, {10, 4}},
	{"permanent-boundary", {2, 2}, {16, 0}},
	{"rubble-detour", {10, 4}, {12, 4}},
	{"isolated-gallery", {10, 3}, {10, GALLERY_ROW}},
};

static const char *json_bool(bool value)
{
	return value ? "true" : "false";
}

static void json_string(FILE *file, const char *value)
{
	const unsigned char *p = (const unsigned char *)value;
	fputc('"', file);
	for (; *p; ++p) {
		if (*p < 0x20) fprintf(file, "\\u%04x", (unsigned)*p);
		else {
			if (*p == '"' || *p == '\\') fputc('\\', file);
			fputc(*p, file);
		}
	}
	fputc('"', file);
}

static void json_grid(FILE *file, struct loc grid)
{
	fprintf(file, "[%d,%d]", grid.x, grid.y);
}

static bool write_build_id(FILE *file, FILE *identity)
{
	char line[1024];
	bool first = true;

	while (fgets(line, sizeof(line), identity)) {
		char *equals = strchr(line, '=');
		if (!equals || (!strchr(line, '\n') && !feof(identity))) return false;
		line[strcspn(line, "\r\n")] = '\0';
		*equals++ = '\0';
		fprintf(file, "%s\n    ", first ? "" : ",");
		json_string(file, line);
		fputs(": ", file);
		json_string(file, equals);
		first = false;
	}
	return !first && !ferror(identity);
}

static void fixture_place_player(struct player *actor, struct loc grid)
{
	square_set_mon(cave, actor->grid, 0);
	actor->grid = grid;
	square_set_mon(cave, grid, -1);
}

static bool fixture_setup(struct player *actor)
{
	int y, x;
	size_t i;

	for (y = 0; y < HEIGHT; ++y) {
		size_t row_width = y < ROOM_ROWS ? strlen(room_map[y]) : 0;
		if (row_width > WIDTH) return false;
		for (x = 0; x < WIDTH; ++x) {
			struct loc grid = loc(x, y);
			int feat = FEAT_PERM;
			if (y == GALLERY_ROW && x > 0 && x <= FEAT_MAX) {
				feat = x - 1;
			} else if ((size_t)x < row_width) {
				for (i = 0; i < N_ELEMENTS(legend); ++i) {
					if (legend[i].glyph == room_map[y][x]) break;
				}
				if (i == N_ELEMENTS(legend)) return false;
				feat = legend[i].feature;
				if (legend[i].room) sqinfo_on(square(cave, grid)->info, SQUARE_ROOM);
				if (legend[i].glow) sqinfo_on(square(cave, grid)->info, SQUARE_GLOW);
			}
			square_set_feat(cave, grid, feat);
		}
	}
	for (i = 0; i < N_ELEMENTS(fixture_flags); ++i) {
		sqinfo_on(square(cave, fixture_flags[i].grid)->info, fixture_flags[i].flag);
	}
	for (i = 0; i < N_ELEMENTS(fixture_traps); ++i) {
		struct trap_kind *kind = lookup_trap(fixture_traps[i].kind);
		struct loc grid = fixture_traps[i].grid;
		struct trap *trap;
		if (!kind) return false;
		trap = mem_zalloc(sizeof(*trap));
		trap->t_idx = kind->tidx;
		trap->kind = kind;
		trap->grid = grid;
		trap->power = fixture_traps[i].power;
		trap->timeout = fixture_traps[i].timeout;
		trf_copy(trap->flags, kind->flags);
		if (fixture_traps[i].visible) trf_on(trap->flags, TRF_VISIBLE);
		square_set_trap(cave, grid, trap);
		sqinfo_on(square(cave, grid)->info, SQUARE_TRAP);
		if (!fixture_traps[i].visible && trf_has(trap->flags, TRF_TRAP))
			sqinfo_on(square(cave, grid)->info, SQUARE_INVIS);
		if (strcmp(fixture_traps[i].kind, "decoy") == 0) cave->decoy = grid;
	}
	actor->grid = walk[0].grid;
	square_set_mon(cave, actor->grid, -1);
	return true;
}

static void write_fixture(FILE *file)
{
	size_t i;
	fprintf(file, "\n  \"fixture\": {\"width\":%d,\"height\":%d,\"gallery_row\":%d,\n    \"map\":[",
		WIDTH, HEIGHT, GALLERY_ROW);
	for (i = 0; i < N_ELEMENTS(room_map); ++i) {
		if (i) fputc(',', file);
		json_string(file, room_map[i]);
	}
	fputs("],\n    \"legend\":[", file);
	for (i = 0; i < N_ELEMENTS(legend); ++i) {
		fprintf(file, "%s[\"%c\",%d,%s,%s]", i ? "," : "", legend[i].glyph,
			legend[i].feature, json_bool(legend[i].room), json_bool(legend[i].glow));
	}
	fputs("],\n    \"flags\":[", file);
	for (i = 0; i < N_ELEMENTS(fixture_flags); ++i) {
		fprintf(file, "%s[", i ? "," : "");
		json_grid(file, fixture_flags[i].grid);
		fputc(',', file);
		json_string(file, fixture_flags[i].name);
		fputc(']', file);
	}
	fputs("],\n    \"traps\":[", file);
	for (i = 0; i < N_ELEMENTS(fixture_traps); ++i) {
		fprintf(file, "%s[", i ? "," : "");
		json_grid(file, fixture_traps[i].grid);
		fputc(',', file);
		json_string(file, fixture_traps[i].kind);
		fprintf(file, ",%u,%u,%s]", (unsigned)fixture_traps[i].power,
			(unsigned)fixture_traps[i].timeout, json_bool(fixture_traps[i].visible));
	}
	fprintf(file, "],\n    \"player\":{\"depth\":%d,\"cur_light\":%d,\"digging\":%d,\"disarm_physical\":%d,\"search\":0,\"gear\":[]}},",
		PLAYER_DEPTH, PLAYER_LIGHT, PLAYER_DIGGING, PLAYER_DISARM);
}

#define FEATURE_CHECK(fn) { #fn, fn }
static const struct {
	const char *name;
	bool (*test)(int);
} feature_checks[] = {
	FEATURE_CHECK(feat_is_magma),
	FEATURE_CHECK(feat_is_quartz),
	FEATURE_CHECK(feat_is_granite),
	FEATURE_CHECK(feat_is_treasure),
	FEATURE_CHECK(feat_is_wall),
	FEATURE_CHECK(feat_is_floor),
	FEATURE_CHECK(feat_is_trap_holding),
	FEATURE_CHECK(feat_is_object_holding),
	FEATURE_CHECK(feat_is_monster_walkable),
	FEATURE_CHECK(feat_is_shop),
	FEATURE_CHECK(feat_is_los),
	FEATURE_CHECK(feat_is_passable),
	FEATURE_CHECK(feat_is_projectable),
	FEATURE_CHECK(feat_is_torch),
	FEATURE_CHECK(feat_is_bright),
	FEATURE_CHECK(feat_is_fiery),
	FEATURE_CHECK(feat_is_no_flow),
	FEATURE_CHECK(feat_is_no_scent),
	FEATURE_CHECK(feat_is_smooth),
};
#undef FEATURE_CHECK

#define SQUARE_CHECK(fn) { #fn, fn }
static const struct {
	const char *name;
	square_predicate test;
} square_checks[] = {
	SQUARE_CHECK(square_isfloor),
	SQUARE_CHECK(square_istrappable),
	SQUARE_CHECK(square_isobjectholding),
	SQUARE_CHECK(square_isrock),
	SQUARE_CHECK(square_isgranite),
	SQUARE_CHECK(square_isperm),
	SQUARE_CHECK(square_ismagma),
	SQUARE_CHECK(square_isquartz),
	SQUARE_CHECK(square_ismineral),
	SQUARE_CHECK(square_hasgoldvein),
	SQUARE_CHECK(square_isrubble),
	SQUARE_CHECK(square_issecretdoor),
	SQUARE_CHECK(square_isopendoor),
	SQUARE_CHECK(square_iscloseddoor),
	SQUARE_CHECK(square_isbrokendoor),
	SQUARE_CHECK(square_isdoor),
	SQUARE_CHECK(square_isstairs),
	SQUARE_CHECK(square_isupstairs),
	SQUARE_CHECK(square_isdownstairs),
	SQUARE_CHECK(square_isshop),
	SQUARE_CHECK(square_isplayer),
	SQUARE_CHECK(square_isoccupied),
	SQUARE_CHECK(square_isknown),
	SQUARE_CHECK(square_ismemorybad),
	SQUARE_CHECK(square_ismark),
	SQUARE_CHECK(square_isglow),
	SQUARE_CHECK(square_isvault),
	SQUARE_CHECK(square_isroom),
	SQUARE_CHECK(square_isseen),
	SQUARE_CHECK(square_isview),
	SQUARE_CHECK(square_wasseen),
	SQUARE_CHECK(square_isfeel),
	SQUARE_CHECK(square_istrap),
	SQUARE_CHECK(square_isinvis),
	SQUARE_CHECK(square_iswall_inner),
	SQUARE_CHECK(square_iswall_outer),
	SQUARE_CHECK(square_iswall_solid),
	SQUARE_CHECK(square_ismon_restrict),
	SQUARE_CHECK(square_isno_teleport),
	SQUARE_CHECK(square_isno_map),
	SQUARE_CHECK(square_isno_esp),
	SQUARE_CHECK(square_isproject),
	SQUARE_CHECK(square_isdtrap),
	SQUARE_CHECK(square_isno_stairs),
	SQUARE_CHECK(square_isopen),
	SQUARE_CHECK(square_isempty),
	SQUARE_CHECK(square_isarrivable),
	SQUARE_CHECK(square_canputitem),
	SQUARE_CHECK(square_isdiggable),
	SQUARE_CHECK(square_iswebbable),
	SQUARE_CHECK(square_is_monster_walkable),
	SQUARE_CHECK(square_ispassable),
	SQUARE_CHECK(square_isprojectable),
	SQUARE_CHECK(square_allowsfeel),
	SQUARE_CHECK(square_allowslos),
	SQUARE_CHECK(square_isstrongwall),
	SQUARE_CHECK(square_isbright),
	SQUARE_CHECK(square_isfiery),
	SQUARE_CHECK(square_islit),
	SQUARE_CHECK(square_isdamaging),
	SQUARE_CHECK(square_isnoflow),
	SQUARE_CHECK(square_isnoscent),
	SQUARE_CHECK(square_iswarded),
	SQUARE_CHECK(square_isdecoyed),
	SQUARE_CHECK(square_iswebbed),
	SQUARE_CHECK(square_seemslikewall),
	SQUARE_CHECK(square_isinteresting),
	SQUARE_CHECK(square_islockeddoor),
	SQUARE_CHECK(square_isunlockeddoor),
	SQUARE_CHECK(square_isplayertrap),
	SQUARE_CHECK(square_isvisibletrap),
	SQUARE_CHECK(square_issecrettrap),
	SQUARE_CHECK(square_isdisabledtrap),
	SQUARE_CHECK(square_isdisarmabletrap),
	SQUARE_CHECK(square_dtrap_edge),
	SQUARE_CHECK(square_changeable),
	SQUARE_CHECK(square_in_bounds),
	SQUARE_CHECK(square_in_bounds_fully),
	SQUARE_CHECK(square_isbelievedwall),
	SQUARE_CHECK(square_isknownpassable),
	SQUARE_CHECK(square_allows_summon),
};
#undef SQUARE_CHECK

/* cave-square.c predicates, with interior-only queries kept off the boundary. */
static bool capture_cave(FILE *file)
{
	int feat, x, y, dir;
	size_t i;
	struct loc match = loc(-1, -1);
	int count;

	update_view(cave, player);
	fputs("\n  \"feature_predicates\":[", file);
	for (i = 0; i < N_ELEMENTS(feature_checks); ++i) {
		if (i) fputc(',', file);
		json_string(file, feature_checks[i].name);
	}
	fputs("],\n  \"square_predicates\":[", file);
	for (i = 0; i < N_ELEMENTS(square_checks); ++i) {
		if (i) fputc(',', file);
		json_string(file, square_checks[i].name);
	}
	fputs("],\n  \"cases\":[\n", file);
	for (feat = 0; feat < FEAT_MAX; ++feat) {
		const char *code = get_feat_code_name(feat);
		fprintf(file, "    {\"name\":\"feature-%d\",\"feature\":%d,\"lookup_code\":%d,\"lookup_name\":%d,\"predicates\":\"",
			feat, feat, lookup_feat_code(code), lookup_feat(f_info[feat].name));
		for (i = 0; i < N_ELEMENTS(feature_checks); ++i)
			fputc(feature_checks[i].test(feat) ? '1' : '0', file);
		fputs("\"},\n", file);
	}
	for (y = 0; y < HEIGHT; ++y) {
		for (x = 0; x < WIDTH; ++x) {
			struct loc grid = loc(x, y);
			const struct square *sq = square(cave, grid);
			bool interior = square_in_bounds_fully(cave, grid);
			fprintf(file, "    {\"name\":\"square-%d-%d\",\"grid\":", x, y);
			json_grid(file, grid);
			fprintf(file, ",\"feature\":%u,\"light\":%d,\"occupant\":%d,\"has_monster\":%s,\"has_object\":%s,\"holds_object\":%s,\"trap\":",
				(unsigned)sq->feat, square_light(cave, grid), sq->mon,
				json_bool(square_monster(cave, grid) != NULL),
				json_bool(square_object(cave, grid) != NULL),
				json_bool(square_holds_object(cave, grid, NULL)));
			if (square_trap(cave, grid)) fprintf(file, "%u", (unsigned)square_trap(cave, grid)->t_idx);
			else fputs("null", file);
			fputs(",\"predicates\":\"", file);
			for (i = 0; i < N_ELEMENTS(square_checks); ++i)
				fputc(square_checks[i].test(cave, grid) ? '1' : '0', file);
			fprintf(file, "\",\"floors_nearby\":%d,\"shop\":%d,\"digging\":%d,\"next_grid\":[",
				count_neighbors(NULL, cave, grid, square_isfloor, true),
				square_shopnum(cave, grid), square_digging(cave, grid));
			for (dir = 1; dir <= 9; ++dir) {
				if (dir > 1) fputc(',', file);
				json_grid(file, next_grid(grid, dir));
			}
			fputc(']', file);
			if (interior) {
				fprintf(file, ",\"walls_cardinal\":%d,\"walls_diagonal\":%d,\"stairs_well\":%s,\"stairs_ok\":%s",
					square_num_walls_adjacent(cave, grid), square_num_walls_diagonal(cave, grid),
					json_bool(square_suits_stairs_well(cave, grid)),
					json_bool(square_suits_stairs_ok(cave, grid)));
			}
			fputs("},\n", file);
		}
	}
	count = count_feats(&match, square_isfloor, true);
	fputs("    {\"name\":\"chunk\",\"start\":", file);
	json_grid(file, player->grid);
	fprintf(file, ",\"monster_count\":%d,\"monster_max\":%d,\"has_first_monster\":%s,\"known_floors\":%d,\"last_floor\":",
		cave_monster_count(cave), cave_monster_max(cave),
		json_bool(cave_monster(cave, 1) != NULL), count);
	json_grid(file, match);
	fputs(",\"decoy\":", file);
	json_grid(file, cave_find_decoy(cave));
	fputs(",\"feature_counts\":[", file);
	for (feat = 0; feat < FEAT_MAX; ++feat)
		fprintf(file, "%s%d", feat ? "," : "", cave->feat_count[feat]);
	fputs("]},\n", file);
	fprintf(file, "    {\"name\":\"outside\",\"grid\":[-1,0],\"in_bounds\":%s,\"interior\":%s}\n",
		json_bool(square_in_bounds(cave, loc(-1, 0))),
		json_bool(square_in_bounds_fully(cave, loc(-1, 0))));
	return true;
}

/* cave-view.c:update_view and cave-map.c:map_info through a fixed walk. */
static bool capture_walk(FILE *file, bool map)
{
	size_t i;
	int x, y;
	if (map) {
		fputs("\n  \"columns\":[\"feature\",\"monster\",\"lighting\",\"in_view\",\"is_player\",\"trap\",\"first_kind\",\"multiple_objects\",\"unseen_object\",\"unseen_money\",\"hallucinate\"],", file);
	} else {
		fputs("\n  \"columns\":[\"light\",\"view\",\"seen\"],", file);
	}
	fputs("\n  \"cases\":[\n", file);
	for (i = 0; i < N_ELEMENTS(walk); ++i) {
		fixture_place_player(player, walk[i].grid);
		player->state.cur_light = walk[i].light;
		OPT(player, view_yellow_light) = walk[i].yellow;
		update_view(cave, player);
		fprintf(file, "%s    {\"name\":\"step-%zu\",\"grid\":", i ? ",\n" : "", i);
		json_grid(file, walk[i].grid);
		fprintf(file, ",\"cur_light\":%d,\"yellow_light\":%s,\"squares\":[\n",
			player->state.cur_light, json_bool(walk[i].yellow));
		for (y = 0; y < HEIGHT; ++y) {
			fputs(y ? ",\n      " : "      ", file);
			for (x = 0; x < WIDTH; ++x) {
				struct loc grid = loc(x, y);
				if (x) fputc(',', file);
				if (map) {
					struct grid_data data;
					map_info(grid, &data);
					fprintf(file, "[%" PRIu32 ",%" PRIu32 ",%d,%s,%s,",
						data.f_idx, data.m_idx, data.lighting,
						json_bool(data.in_view), json_bool(data.is_player));
					if (data.trap) fprintf(file, "%u", (unsigned)data.trap->t_idx);
					else fputs("null", file);
					fprintf(file, ",%s,%s,%s,%s,%s]", json_bool(data.first_kind != NULL),
						json_bool(data.multiple_objects), json_bool(data.unseen_object),
						json_bool(data.unseen_money), json_bool(data.hallucinate));
				} else {
					fprintf(file, "[%d,%s,%s]", square_light(cave, grid),
						json_bool(square_isview(cave, grid)),
						json_bool(square_isseen(cave, grid)));
				}
			}
		}
		fputs("\n    ]}", file);
	}
	fputc('\n', file);
	return true;
}

static bool capture_view(FILE *file)
{
	return capture_walk(file, false);
}

static bool capture_mapinfo(FILE *file)
{
	return capture_walk(file, true);
}

/* cave-view.c:distance,los and cave.c:motion_dir on named grid pairs. */
static bool capture_distance(FILE *file)
{
	size_t i;
	fputs("\n  \"cases\":[\n", file);
	for (i = 0; i < N_ELEMENTS(pairs); ++i) {
		struct loc from = pairs[i].from, to = pairs[i].to;
		fprintf(file, "%s    {\"name\":\"%s\",\"from\":", i ? ",\n" : "", pairs[i].name);
		json_grid(file, from);
		fputs(",\"to\":", file);
		json_grid(file, to);
		fprintf(file, ",\"distance\":%d,\"los\":%s,\"motion_dir\":%d}",
			distance(from, to), json_bool(los(cave, from, to)), motion_dir(from, to));
	}
	fputc('\n', file);
	return true;
}

/* cave.c:scatter,scatter_ext with independent quick-RNG starts. */
static bool capture_scatter(FILE *file)
{
	static const struct {
		const char *name;
		uint32_t seed;
		struct loc origin;
		int radius;
		bool need_los;
		bool floors_only;
	} cases[] = {
		{"zero-radius", 0, {2, 2}, 0, false, false},
		{"radius-three", 1, {3, 3}, 3, false, false},
		{"need-los", 17, {3, 3}, 4, true, false},
		{"floor-filter", 314159, {7, 2}, 5, true, true},
		{"isolated-floor-filter", 4294967295U, {10, GALLERY_ROW}, 0, false, true},
	};
	size_t i;
	fputs("\n  \"cases\":[\n", file);
	Rand_quick = true;
	for (i = 0; i < N_ELEMENTS(cases); ++i) {
		struct loc single, places[8];
		int count, j;
		uint32_t after_single;
		Rand_value = cases[i].seed;
		scatter(cave, &single, cases[i].origin, cases[i].radius, cases[i].need_los);
		after_single = Rand_value;
		Rand_value = cases[i].seed;
		count = scatter_ext(cave, places, N_ELEMENTS(places), cases[i].origin,
			cases[i].radius, cases[i].need_los, cases[i].floors_only ? square_isfloor : NULL);
		fprintf(file, "%s    {\"name\":\"%s\",\"seed\":%" PRIu32 ",\"from\":",
			i ? ",\n" : "", cases[i].name, cases[i].seed);
		json_grid(file, cases[i].origin);
		fprintf(file, ",\"radius\":%d,\"need_los\":%s,\"floors_only\":%s,\"requested\":%zu,\"scatter\":",
			cases[i].radius, json_bool(cases[i].need_los), json_bool(cases[i].floors_only),
			(size_t)N_ELEMENTS(places));
		json_grid(file, single);
		fprintf(file, ",\"after_scatter\":%" PRIu32 ",\"scatter_ext\":[", after_single);
		for (j = 0; j < count; ++j) {
			if (j) fputc(',', file);
			json_grid(file, places[j]);
		}
		fprintf(file, "],\"after_scatter_ext\":%" PRIu32 "}", Rand_value);
	}
	fputc('\n', file);
	return true;
}

/* player-path.c:find_path,prepare_pfdistances and run_step. The public
 * run_step entry point uses run_init and run_test on a normal running path. */
static bool capture_path(FILE *file)
{
	int x, y;
	size_t i;
	for (y = 0; y < HEIGHT; ++y)
		for (x = 0; x < WIDTH; ++x) square_memorize(cave, loc(x, y));
	fputs("\n  \"only_known_cost\":true,\n  \"forbid_traps_cost\":false,\n  \"cases\":[\n", file);
	for (i = 0; i < N_ELEMENTS(pairs); ++i) {
		struct pfdistances *costs;
		int16_t *steps = NULL;
		struct loc from = pairs[i].from, to = pairs[i].to;
		int count = find_path(player, from, to, &steps);
		int turns, j;
		costs = prepare_pfdistances(player, from, true, false);
		turns = costs ? pfdistances_to_turncount(costs, to) : -1;
		if (costs) release_pfdistances(costs);
		fprintf(file, "    {\"name\":\"%s\",\"from\":", pairs[i].name);
		json_grid(file, from);
		fputs(",\"to\":", file);
		json_grid(file, to);
		fprintf(file, ",\"turns\":%d,\"step_count\":%d,\"steps\":[", turns, count);
		for (j = 0; j < count; ++j) fprintf(file, "%s%d", j ? "," : "", steps[j]);
		mem_free(steps);
		fputs("]},\n", file);
	}
	fixture_place_player(player, loc(1, 6));
	update_view(cave, player);
	fputs("    {\"name\":\"run-east\",\"from\":[1,6],\"steps\":[", file);
	for (i = 0; i < 10; ++i) {
		int direction = i ? 0 : DIR_E;
		run_step(direction);
		cmdq_flush();
		fprintf(file, "%s{\"direction\":%d,\"grid\":", i ? "," : "", direction);
		json_grid(file, player->grid);
		fprintf(file, ",\"running\":%d,\"energy\":%d}",
			player->upkeep->running, player->upkeep->energy_use);
		if (!player->upkeep->running) break;
	}
	fputs("]}\n", file);
	return true;
}

typedef bool (*capture_fn)(FILE *);

static capture_fn find_capture(const char *command)
{
	if (strcmp(command, "vec-cave") == 0) return capture_cave;
	if (strcmp(command, "vec-view") == 0) return capture_view;
	if (strcmp(command, "vec-mapinfo") == 0) return capture_mapinfo;
	if (strcmp(command, "vec-path") == 0) return capture_path;
	if (strcmp(command, "vec-scatter") == 0) return capture_scatter;
	if (strcmp(command, "vec-distance") == 0) return capture_distance;
	return NULL;
}

bool oracle_vec_cave_supported(const char *command)
{
	return find_capture(command) != NULL;
}

static bool capture_fixture(FILE *file, capture_fn capture)
{
	struct player *saved_player = player;
	struct chunk *saved_cave = cave;
	bool saved_quick = Rand_quick;
	uint32_t saved_value = Rand_value;
	struct player_upkeep upkeep = {0};
	int16_t timed[TMD_MAX] = {0};
	struct equip_slot weapon = {.name = "weapon"};
	struct player actor = {0};
	struct chunk *known = cave_new(HEIGHT, WIDTH);
	struct chunk *actual = cave_new(HEIGHT, WIDTH);
	bool okay;

	actor.upkeep = &upkeep;
	actor.timed = timed;
	actor.cave = known;
	actor.state.cur_light = PLAYER_LIGHT;
	actor.state.skills[SKILL_DIGGING] = PLAYER_DIGGING;
	actor.state.skills[SKILL_DISARM_PHYS] = PLAYER_DISARM;
	actor.body.count = 1;
	actor.body.slots = &weapon;
	actor.depth = actual->depth = known->depth = PLAYER_DEPTH;
	player = &actor;
	cave = actual;
	okay = fixture_setup(&actor);
	if (okay) {
		write_fixture(file);
		okay = capture(file);
		fputs("  ]\n}\n", file);
	}
	player = saved_player;
	cave = saved_cave;
	Rand_quick = saved_quick;
	Rand_value = saved_value;
	cave_free(actual);
	cave_free(known);
	return okay;
}

bool oracle_vec_cave(const char *command, const char *output_directory)
{
	char path[1024], identity_path[1024];
	FILE *identity, *file;
	capture_fn capture = find_capture(command);
	bool okay;

	/* The commands run before entering a dungeon so a run probe cannot
	 * disturb a live character or its command queue. */
	if (!capture || !z_info || !f_info || character_dungeon) return false;
	if (snprintf(path, sizeof(path), "%s/%s.json", output_directory, command)
		>= (int)sizeof(path)) return false;
	if (snprintf(identity_path, sizeof(identity_path), "%s/BUILD_ID", output_directory)
		>= (int)sizeof(identity_path)) return false;
	identity = fopen(identity_path, "r");
	if (!identity) return false;
	file = fopen(path, "wbx");
	if (!file) {
		fclose(identity);
		return false;
	}
	fputs("{\n  \"format\":\"angband-rs/vector@1\",\n  \"name\":", file);
	json_string(file, command);
	fputs(",\n  \"build\":{", file);
	okay = write_build_id(file, identity);
	if (fclose(identity)) okay = false;
	if (okay) {
		fputs("\n  },", file);
		okay = capture_fixture(file, capture);
	}
	if (ferror(file)) okay = false;
	if (fclose(file)) okay = false;
	if (!okay) remove(path);
	return okay;
}
