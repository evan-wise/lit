# Stories

## The main finding

Classic children's stories are too hard for a child who has just learned
three-letter words. In every public domain text measured, fewer than 12% of the
words were simple three-letter words of the "cat" kind. The child would have to
guess the rest, which is the habit we are trying to avoid.

So there are two separate needs:

1. **Stories a child reads.** Written by us, using only letters already taught
   plus a few named exceptions such as "the". A test checks this automatically.
2. **Stories read to a child.** Classics, narrated by the app or a grown-up,
   with words highlighted as they are spoken. Children read them alone much
   later.

## Candidates measured

Texts are from Project Gutenberg. "Cat-like" means consonant, vowel, consonant.

| Text                                    | Words | Words per sentence | Words of 7+ letters | Cat-like words |
| --------------------------------------- | ----- | ------------------ | ------------------- | -------------- |
| McGuffey's Eclectic Primer (whole book) | 3,341 | 9.4                | 2.9%                | 11.7%          |
| McGuffey's First Reader (whole book)    | 6,447 | 9.7                | 5.5%                | 7.7%           |
| Smythe: Little Red Riding-Hood          | 430   | 10.0               | 3.7%                | 8.8%           |
| Smythe: The Little Match Girl           | 609   | 7.7                | 7.7%                | 6.6%           |
| Brooke: The Three Little Pigs           | 1,034 | 18.5               | 4.4%                | 9.1%           |
| Potter: The Tale of Peter Rabbit        | 1,017 | 15.4               | 13.2%               | 7.2%           |
| Aesop: The Ants and the Grasshopper     | 139   | 12.6               | 9.4%                | 0.7%           |
| Aesop: The Lion and the Mouse           | 193   | 12.9               | 7.8%                | 6.2%           |
| Aesop: The Crow and the Pitcher         | 114   | 16.3               | 7.0%                | 3.5%           |
| Aesop: The Hare and the Tortoise        | 196   | 16.3               | 11.7%               | 8.2%           |
| Aesop: The North Wind and the Sun       | 219   | 16.8               | 15.1%               | 6.4%           |

## Recommended use

| Stage                     | Source                                                                                                                                                                                   | Notes                                                                                        |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Just learned short words  | Our own stories about Wiz                                                                                                                                                                | Sixteen are in the app, from `crates/lit-core/src/stories.rs`                                |
| Early independent reading | [Smythe, _A Primary Reader_](https://www.gutenberg.org/ebooks/7841) (1896)                                                                                                               | The best find: short sentences and a word list before each section, retold for first graders |
| Early independent reading | [McGuffey's Primer](https://www.gutenberg.org/ebooks/14642) (1881 to 1909)                                                                                                               | Useful sentence patterns, dated content. Rewrite rather than reuse                           |
| Read aloud, short         | [_The Aesop for Children_](https://www.gutenberg.org/ebooks/19994)                                                                                                                       | 114 to 220 words each, ideal for one sitting                                                 |
| Read aloud, longer        | [Peter Rabbit](https://www.gutenberg.org/ebooks/14838), [The Three Little Pigs](https://www.gutenberg.org/ebooks/18155), [The Golden Goose Book](https://www.gutenberg.org/ebooks/15661) | Split into parts                                                                             |

Suggested first story pack, not built yet: The Lion and the Mouse, The Crow and
the Pitcher, The Hare and the Tortoise, The Ants and the Grasshopper, and
Smythe's Little Red Riding-Hood.

**Leave out or rewrite:** Smythe's Little Match Girl (the child dies), Aesop's
fables where an animal is eaten as the lesson, and McGuffey passages that mock a
child's weight or treat disability as a moral prop.

## How stories work in the app

- A story opens once the child knows the sound of every letter, and pair of
  letters, in it and reads three words reliably. The first need only seven
  letters (m, s, a, t, i, n, f), so that reading by oneself starts long before
  the alphabet is done. Each after that adds one or two, and the last two have
  people talking and little words known by sight, on the way to real books.
  Pretend children who practise every day get there in about three to five
  weeks. A grown-up can open them all sooner.
- The child reads first. Pressing a word sounds it out; pressing Wiz reads the
  page.
- The pictures do nothing when pressed, because hotspots distract (see
  [early-reading.md](early-reading.md)).
- Finishing a story takes the place of a sitting, so the daily limit still
  holds. Evan decided that a child who has got this far may choose stories for
  every sitting.

## Rights

- These texts are public domain **in the United States**. Elsewhere the term
  usually runs from the author's or illustrator's death, commonly 70 years.
  Check each one before releasing outside the US. For example, Milo Winter, who
  illustrated the Aesop, died in 1956 according to general reference sources, so
  his pictures would leave copyright in life-plus-70 countries in January 2027.
- "Project Gutenberg" is a trademark. Take the text, remove their header and
  name, and we are outside their licence terms.
- Peter Rabbit's _characters_ are also subject to trademarks. Use the story, but
  do not market with the character.
- We should draw our own pictures regardless, to match the app.

Publication details for Smythe come from a
[University of Pennsylvania library record](https://find.library.upenn.edu/catalog/9977953480603681)
[secondary].
