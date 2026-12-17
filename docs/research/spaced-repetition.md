# Spaced repetition for small children

## Recommendation

Use **Leitner boxes with trial-based lags**, spread over **three short sessions
a day**. Keep the full review history on the device so a fitted model such as
FSRS can be tested against it later.

FSRS is the best open algorithm for adults with flashcards. It is the wrong
starting point here, for the reasons below.

## Evidence in small children

Good evidence exists, though none of it compares scheduling _algorithms_ with
this age group.

**Phonics in real classrooms, mean age five and a half.** Seabrook, Brown and
Solity (2005), Experiment 3, is the closest study to what we are building. One
class had three 2-minute phonics sessions a day; another had one 6-minute
session covering the same material. After two weeks the first had gained 8.3
points and the second 1.3 (p < 0.01). [[full]](https://doi.org/10.1002/acp.1066)

The authors describe this as six times the improvement. Treat it as encouraging,
not as a number to quote:

- Each condition was one class with its own teacher, so the teacher and the
  schedule cannot be told apart.
- The classes differed at the start. Ten of 34 children were excluded to match
  them, leaving 12 in each group.
- The final test came one day after teaching ended.

**Three year olds.** Spaced presentation beat massed for both memory and
learning categories (Vlach, Sandhofer and Kornell 2008).
[[abstract]](https://doi.org/10.1016/j.cognition.2008.07.013)

**Five to seven year olds.** Spacing lessons out improved how well children
generalised science concepts (Vlach and Sandhofer 2012, N = 36).
[[abstract]](https://pmc.ncbi.nlm.nih.gov/articles/PMC3399982)

**How long the gap should be.** Toppino and DeMesquita (1984) tested five, seven
and nine year olds. An immediate repeat was clearly worst. Three items in
between was much better, and six was not significantly better than three.
Reported in [Seabrook et al.](https://doi.org/10.1002/acp.1066) [full]

**A contrary result.** In primary vocabulary lessons, Goossens et al. (2016)
found no benefit from spreading practice over two weeks instead of one.
[[abstract]](https://doi.org/10.1002/acp.3245) Very long gaps may not pay off.

**Known items mixed with new ones.** A computer tutor that slipped new letter
sounds in among known ones helped all four kindergartners in a small study
(Volpe et al. 2011). [[abstract]](https://doi.org/10.1002/pits.20557) It also
keeps a session encouraging.

## Comparing algorithms

Figures are from the
[open-spaced-repetition benchmark](https://github.com/open-spaced-repetition/srs-benchmark),
about 10,000 Anki users. [full] Lower log loss is better. AVG always predicts
the user's average and is the bar any real algorithm should clear.

| Algorithm                              | Next-day reviews only | Counting same-day reviews |
| -------------------------------------- | --------------------- | ------------------------- |
| FSRS-7 (34 fitted parameters)          | 0.340                 | 0.321                     |
| FSRS-7 with default parameters         | 0.362                 | 0.340                     |
| FSRS-6 (21 fitted parameters)          | 0.346                 | **0.384**                 |
| Recent-success average (no parameters) | 0.337                 | 0.330                     |
| AVG baseline                           | 0.395                 | **0.382**                 |
| Half-life regression (Duolingo)        | 0.469                 | 0.705                     |

Articles online give scores for SM-2 and Leitner from this benchmark. Neither is
in its current results tables, so those figures are not repeated here.

What this means for Lit:

1. **Same-day repeats dominate for us**, and there FSRS-6 does no better than
   the baseline. FSRS-7 fixes this.
2. **A parameter-free average of recent successes is competitive.** Simplicity
   costs little.
3. **Default parameters come from people who chose to use Anki.** Nothing
   suggests they describe a four year old.
4. **We cannot fit parameters well.** One child produces little data, and
   pooling children's data is ruled out by our privacy position.
5. **The problem is small.** FSRS earns its keep on thousands of cards. We have
   26 letters, seen from a few directions, and some words.
6. **Grades are noisy.** A three-choice question is right by luck a third of the
   time, and children cannot rate their own recall.

## The design

An item is a _skill_: one letter or word in one direction. Finding `m` when you
hear its name and drawing `m` from memory are scheduled separately.

| Box               | Comes back after  |
| ----------------- | ----------------- |
| 0 (new or missed) | 3 other exercises |
| 1                 | 6 other exercises |
| 2                 | 1 day             |
| 3                 | 3 days            |
| 4                 | 7 days            |
| 5                 | 14 days           |

- Right first time moves up one box. From box 2 on, an item can only move up
  once it is due, so it cannot be rushed through in one sitting.
- A miss drops two boxes rather than back to the start, because slips are common
  at this age.
- A wrong try followed by the right answer leaves the box unchanged. Two wrong
  tries count as a miss.
- "Mastered" means box 3 or above, which takes successes on at least two days.
- At most four unsettled items (boxes 0 and 1) at a time. Four is the smallest
  number that leaves three others between repeats on a child's first day.
- A new letter is shown and named before it is ever asked about.
- A session is 10 exercises, or one story read to the end. Three sessions a day,
  at least an hour apart. This is both the spacing plan and the daily screen
  limit.

The 3 and 6 exercise lags follow Toppino and DeMesquita. The day intervals are
conventional and unproven for this age.

## When to revisit

With consenting families' exported histories, replay them through FSRS-7 and
compare its log loss with this scheduler's. Switch only if it wins clearly. The
[`fsrs`](https://crates.io/crates/fsrs) crate is at 7.0.0; `rs-fsrs` has not
been released since 2024.
