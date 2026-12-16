# Design directions

Open `index.html` in a browser. Each candidate is a working page with the same short
run: a home screen, one letter question, one reading question, and a celebration.

| | A. Inside the Fruit | B. Big Shapes | C. Book Street |
| --- | --- | --- | --- |
| World | A cut-open fruit, eaten from within | Blocks of colour, edge to edge | Books standing as a street of houses |
| Wiz is | A soft, fat worm | A pull-along toy made of discs | A folded ribbon bookmark |
| Line | Wobbly ink, varied weight | Even, black, very heavy | Even, deep blue, solid sides |
| Answers are | Seeds he eats | Whole areas of the screen | Doors that open |
| Progress is | How far he has tunnelled | Discs filling in on his body | Windows lighting up |
| Favourite colour changes | Which fruit it is | The whole palette | Wiz and his door |
| Strength | Funniest. Most loveable Wiz | Clearest. Biggest targets, cheapest to build | Best fit with reading. Room to grow into stories |
| Risk | Busiest screen, most animation work | Least of a world to explore | Most detail on a small phone |

## Recommendation

**C, Book Street, with B's habit of filling the screen for questions.** It is the only
one whose world is about books. Doors suit every kind of exercise, windows give a
child a map of what they know without points or streaks, and later stories have
somewhere to live: each is a book on the street. Wiz as a bookmark is also the least
like any other app's mascot.

## Shared by all three

- Letters use the same pen strokes as the app, not a font.
- Wrong answers are quiet: a letter rolls away, fades, or opens on an empty room.
- Celebrations come after the answer and show what it means (m for moon).
- Motion is cut short when the device asks for reduced motion.
- Every target works with a keyboard.

`shared.js` builds each palette from one colour. It keeps the favourite colour as it
is, finds a dark, a light and an ink in the same hue, and picks the companion colours
furthest from it. B shows this best.

Not yet designed: drawing, spelling, saying aloud, the rest and bedtime screens, and
the grown-ups' pages.
