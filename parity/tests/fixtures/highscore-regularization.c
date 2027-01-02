#include "angband.h"
#include "score.h"

static struct high_score score(char name, const char *points, bool winner)
{
	struct high_score s = { 0 };
	if (!name) return s;
	strcpy(s.what, "4.2");
	strcpy(s.pts, points);
	strcpy(s.gold, "1");
	strcpy(s.turns, "1");
	strcpy(s.uid, "1");
	strcpy(s.p_r, "1");
	strcpy(s.p_c, "1");
	strcpy(s.cur_lev, "1");
	strcpy(s.cur_dun, "1");
	strcpy(s.max_lev, "1");
	strcpy(s.max_dun, "1");
	strcpy(s.how, winner ? WINNING_HOW : "slain");
	s.who[0] = name;
	return s;
}

static void emit(int index, struct high_score scores[], size_t size)
{
	printf("%d\t", index);
	for (size_t i = 0; i < size; i++) putchar(highscore_valid(&scores[i]) ? '1' : '0');
	bool changed = highscore_regularize(scores, size);
	bool again = highscore_regularize(scores, size);
	const struct high_score near = score('X', "12", false);
	const struct high_score winner = score('Y', "12", true);
	const struct high_score low = score('Z', "-9", false);
	printf("\t%d\t%d\t%zu\t%zu\t%zu\t", changed, again,
		highscore_where(&near, scores, size), highscore_where(&winner, scores, size),
		highscore_where(&low, scores, size));
	for (size_t i = 0; i < size; i++) putchar(scores[i].who[0] ? scores[i].who[0] : '-');
	putchar('\t');
	for (size_t i = 0; i < size; i++) putchar(scores[i].who[5] ? scores[i].who[5] : '-');
	putchar('\n');
}

int main(int argc, char **argv)
{
	if (argc != 2) return 1;
	puts("case\tvalid\tchanged\tagain\twhere12\twhere_win12\twhere_low\torder\tsuffix");
	struct high_score a[] = { score('A', "15", true), score('B', "12", false), score('C', "3", false), score(0, "", false) };
	a[3].who[5] = 'q';
	emit(0, a, N_ELEMENTS(a));
	struct high_score b[] = { score(0, "", false), score('D', "0xC", false), score('E', "14", true), score('F', "014", false), score(0, "", false) };
	b[0].who[5] = 'r';
	b[4].who[5] = 's';
	emit(1, b, N_ELEMENTS(b));
	struct high_score c[] = { score('G', "09", false), score('H', " -5", false), score('I', "11", true), score('J', "13", false), score('K', "10x", false) };
	memset(c[2].how, '!', sizeof(c[2].how));
	emit(2, c, N_ELEMENTS(c));
	struct high_score d[] = { score('L', "12", false), score('M', "-2", false), score('N', "54", true), score('O', "54", true), score('P', "+12", false) };
	emit(3, d, N_ELEMENTS(d));
	struct high_score e[] = { score(0, "", false), score(0, "", false), score('Q', "  ", false), score('R', "10", false) };
	e[1].gold[0] = '2';
	e[3].who[5] = 't';
	emit(4, e, N_ELEMENTS(e));
	return 0;
}
