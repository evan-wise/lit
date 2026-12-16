# Lit: original brief

> Learn to read. Have fun!

The owner's brief, kept verbatim in substance so later decisions can be checked
against it.

An educational application for toddlers and young children learning to read.

## Tech

Full stack Rust with Dioxus, building for Web, iOS, and Android.

## Design

- Minimal text elements / focus on nice SVG icons, the app will be used by
  pre-literate children and their caregivers.
- Thick, cartoonish outlines. Cute animated SVG character. Bright primary
  colors.
  - The mascot is Wiz the Bookworm. He has glasses.
- Fun interactions to celebrate success and game-like elements to make the app
  interesting, but keep the focus on education and cap exercises for the day to
  discourage excessive screen time.
- Support for generating custom palette from the child's favorite color.
- Progress through levels (letter recognition, letter sounds, phonics, reading
  short words, word recognition, etc.)
- Work from all directions, e.g., show a letter and ask the child to name it,
  name a letter and ask the child to draw it.
  - Use speech to text and text to speech as needed!
- The app must be able to work offline. Downloading packs of new stories or
  optional functionality that depends on the back-end is acceptable, but the
  basic functionality should work anywhere!

## Research

- Best practices for Rust and Claude Code.
- Do a comprehensive review of the early childhood education research on reading
  learning.
  - Incorporate vetted techniques like phonics and techniques with good support
    in the literature.
- Simple, public domain stories for kids to incorporate into the app as reading
  practice at higher levels.
- Look into spaced-repetition algorithms to improve recall. Determine which
  would be best, bonus points if you can find studies on small children!
- Consider monetization strategies. Models based on ads and data collection are
  completely unacceptable. Our goal is to help children!

## First checkpoint

Complete all research tasks, generate 3 candidates for visual design (including
the mascot, absolutely no slop, stay away from well-worn patterns like the beige
page), and build out a proof of concept (no styling, just defaults) covering
basic letter recognition through reading 3 letter words. Make frequent small
commits (ideally under 100 lines of changes, but this is not a hard rule).
