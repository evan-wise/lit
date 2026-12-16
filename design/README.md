# Design

**Chosen: Book Street, with screen-filling questions.** Open `book-street.html`.

- **The street** is home. Books stand as houses, a window lights up for each
  letter learned, and the open door starts a sitting.
- **Questions** come from walking in through that door. The books are now so
  close that their covers fill the screen, and each cover is one answer.
- **Answers** open like flaps. The right one shows its picture, then grows to
  fill the screen. A wrong one opens on a blank page.
- **Wiz** is a folded ribbon bookmark in the child's favourite colour. He hangs
  in his own strip, apart from the answers, so that he never hints at one.

The app now has this look, so it is the place to judge and change it. The page
here is the sketch it grew from. Since then:

- **The first thing a child does is choose a favourite colour.** Wiz is blank
  paper until he is given one. The palette on the street leads back there.
- **One colour sets the rest.** It paints Wiz, his house and one of the answers,
  and picks a sky and companions that stand apart from it
  (`lit-core/src/palette.rs`).
- **Wiz unfolds** a little with each answer in a sitting, most visibly on wide
  screens.
- **Every word has a drawing** in `crates/lit-app/assets/pictures.svg`.
- **Rest** is a closed door and a sleeping Wiz; the end of the day is night.

- **The family lives on the street.** The child stands by the shelf with their
  name, and the grown-ups' portrait leads to their page. Every choice of skin,
  hair, beard, headwear and glasses is open to anyone
  (`crates/lit-app/assets/people.svg`).
- **The grown-ups' page is a stack of books lying flat**, one for each subject.
  It has the same paints and outlines as the rest, with words.
- **Headings are in Wiz's own lettering**, drawn from the same pen strokes as
  the letters being taught. A name that cannot be drawn that way uses the
  device's font.
- **An open book appears** on the house Wiz stands on once a story can be read.
  Story scenes are put together in `crates/lit-app/src/scenes.rs`.

## The three candidates

`index.html` shows them side by side.

|                          | A. Inside the Fruit                 | B. Big Shapes                                | C. Book Street                                   |
| ------------------------ | ----------------------------------- | -------------------------------------------- | ------------------------------------------------ |
| World                    | A cut-open fruit, eaten from within | Blocks of colour, edge to edge               | Books standing as a street of houses             |
| Wiz is                   | A soft, fat worm                    | A pull-along toy made of discs               | A folded ribbon bookmark                         |
| Line                     | Wobbly ink, varied weight           | Even, black, very heavy                      | Even, deep blue, solid sides                     |
| Answers are              | Seeds he eats                       | Whole areas of the screen                    | Doors that open                                  |
| Progress is              | How far he has tunnelled            | Discs filling in on his body                 | Windows lighting up                              |
| Favourite colour changes | Which fruit it is                   | The whole palette                            | Wiz and his door                                 |
| Strength                 | Funniest. Most loveable Wiz         | Clearest. Biggest targets, cheapest to build | Best fit with reading. Room to grow into stories |
| Risk                     | Busiest screen, most animation work | Least of a world to explore                  | Most detail on a small phone                     |

## Shared by all

- Letters use the same pen strokes as the app, not a font.
- Wrong answers are quiet: a letter rolls away, fades, or opens on an empty
  room.
- Celebrations come after the answer and show what it means (m for moon).
- Motion is cut short when the device asks for reduced motion.
- Every target works with a keyboard.

`shared.js` builds each palette from one colour. It keeps the favourite colour
as it is, finds a dark, a light and an ink in the same hue, and picks the
companion colours furthest from it. B shows this best. Book Street uses it for
Wiz and his door only.
