# Design: Book Street

The app is the place to judge and change the look. This page says what it means.

- **The street** is home. Books stand as houses, a window lights up for each
  letter learned, and the open door starts a sitting. The houses lean, but stand
  still, as a door that moves is hard to press.
- **The time of day in Wiz's world** goes by sittings, not by the clock: the sun
  is low before the first, high after it, and sets with the last. Clouds pass in
  front of it.
- **Animals drop by**, by chance, on a roof or in front of the houses
  (`street/visitors.rs`). On the street they come once their first letter is
  known.
- **Home moves on.** When every window of a place is lit, a new one turns up at
  the end of a sitting: small letters light the street, capitals the seaside,
  and words the woods. A signpost leads back to earlier ones.
- **Things for Wiz to wear turn up** in a toy box at the end of a sitting, close
  together at first. Like the places, they are never promised, counted or shown
  before they are there, so they stay a surprise and never become the point
  (`surprises.rs`). He is dressed up from the palette, and wears it everywhere
  but in stories.
- **Painting** is behind the palette too: crayons on paper, one for each finger.
  The picture stays while the app is open, and is never kept or judged.
- **Most things can be poked, for no reason but fun.** The animals and the sun
  say their names, clouds rain, and somebody peeps out of a dark window. A word,
  its picture and Wiz's hint can be heard again as often and as fast as a child
  likes (`data-poke`). None of it leads anywhere, counts, or is kept.
- **It is printed with a potato, just a little.** Lines waver, colour lands
  slightly to one side of them, and there is grain where the paint did not take
  (`hand.rs`, `print.css`). The grain is in the paint of each thing (`Inks`), so
  it turns and hops with it. Skies stay clean, and so do faces and letters:
  grain on skin looks like spots, and the shapes of letters are the lesson.
  Grown-ups' pages and the app's icon are printed too.
- **Questions** come from walking in through that door. The answers are on toys,
  all of one size: blocks in a pile, books on a shelf, drawings taped to the
  wall or wagons of a train. Letters are drawn on paper or a chalkboard. Which
  one goes by turns, so it is never a hint (`toys.rs`).
- **Answers** open. The right one has its picture inside, and then the answer
  fills the screen. A wrong one is empty.
- **Wiz** is a folded ribbon bookmark in the child's favourite colour. He hangs
  in his own strip, apart from the answers, so that he never hints at one. He
  has eyebrows and a mouth to talk with, and no arms: whether he is a bookmark
  or a bookworm is left open, and a bit silly. He unfolds a little with each
  answer in a sitting, most visibly on wide screens.
- **The first thing a child does is choose a favourite colour.** Wiz is blank
  paper until he is given one. The palette on the street leads back there.
- **One colour sets the rest.** It paints Wiz, the house with the door and one
  of the answers, and picks a sky and companions that stand apart from it
  (`crates/lit-core/src/palette.rs`).
- **Letters and headings** are drawn from the same pen strokes, not a font. A
  name that cannot be drawn that way uses the device's font.
- **Every word has a drawing** in `crates/lit-app/assets/pictures.svg`.
- **Celebrations** come after the answer and show what it means (m for moon).
  Around an answer found without help there is also a party: the family pops up
  or comes by train, paint splashes, paper falls, crayons draw, or books fly.
  They take turns, whatever the question was (`party.rs`).
- **The way home is in the top right corner of every page**, away from resting
  palms. On wide screens Wiz hangs from a rail below it.
- **Rest** is a closed door and a sleeping Wiz; the end of the day is night.
- **The family lives on the street.** The children look over a ledge along the
  bottom, holding on to it, their clothes in sight. The grown-ups look on from a
  cloud in the top right corner, which leads to their pages. Everyone is drawn
  from head to toe, whatever hides them, so they can move freely (`Pose`). Every
  choice of skin, hair, beard, headwear and glasses is open to anyone
  (`crates/lit-app/assets/people.svg`).
- **The child's name is painted on the ledge.** A rainbow runs through it now
  and then, and pressing it says it: in a grown-up's recording, or else the
  device's own voice, or else letter by letter.
- **Brothers and sisters stand there too**, always in sight. The one whose turn
  it is comes first, bigger, with their name below, and the street wears their
  colour. Pressing another child makes it their turn, with no PIN and nothing to
  read.
- **The grown-ups' pages are a notebook**: lined paper with taped-in photos,
  highlighted titles and crayon drawings in the empty places. It opens at its
  contents, and each page leads on to the next (`notebook.rs`). After the PIN
  the grown-ups on the page cheer, or shake their heads if it was wrong.
- **An open book appears** on the house Wiz stands on once a story can be read.
  Story scenes are put together in `crates/lit-app/src/scenes.rs`.
- **Things move the way they do in life.** In a celebration a bus drives in, a
  fish swims and the moon rises (`movement` in `art.rs`), and the letters hop in
  the order they are read. In story pictures steam rises and the sun turns.
  Nothing in a story picture answers to being pressed.
- **The street is quietly alive.** Clouds drift, windows light up one by one,
  and a lit window says its letter. Wiz looks where the child touches.
- **Sounds are small and soft**, made in `platform/sounds.js`, and quieter than
  the voice. A wrong answer has no sound of its own, so that it is never the
  more interesting one.
- **Calm is a choice.** “Keep things calm” on the grown-ups' page stops the
  sounds and anything that moves by itself.
- **Things to press wiggle now and then**, one at a time and never on a beat.
  The way in comes up most. Answers wiggle together, so that none is a hint, and
  ways out, words being read and what a grown-up judges do not
  (`platform/wiggle.js`).
- **Every press gets the same answer**: the thing sinks under the finger with a
  ring around it, and springs back.
- **A light touch is enough.** On the child's screens a press counts when the
  finger lifts, even if it slid, rested, just missed, or another hand is on the
  glass. A browser's own click is dropped in each of those cases.
- **Small hands slip, tap twice and keep tapping.** Nothing zooms and a long
  press opens nothing. Nothing can be pressed while a screen arrives, for two
  thirds of a second, or just after a press. A tap in that time gets a soft
  ring, and puts the end off a little, so a run of taps never answers a question
  unseen (`press.js`).
- **A page turns before each question**, and is gone in under half a second.
- **Pictures have joints**: ears, wings, wheels and tails, by the classes on
  them in `pictures.svg`, moved by `joints.css`. They move once the child has
  answered and when something new is shown, never in the choices.
- **Nobody is left stuck.** If nothing is touched for 14 seconds, Wiz leans in
  and asks again, twice at most.
- **Everyone can use it.** Motion is cut short when the device asks for reduced
  motion, and everything that can be pressed works with a keyboard.

## How it was chosen

Evan picked Book Street from three candidates, and took the screen-filling
questions from another, Big Shapes. The third was Inside the Fruit. The working
sketches were removed once the app replaced them. To see them again:

```sh
git archive --prefix=old/ e28ad0e design | tar -x -C /tmp
```

Then open `/tmp/old/design/index.html`.
