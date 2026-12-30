# Moving Lit without losing progress

Two moves are ahead: the web app to a domain of our own, and the Android app to
a store key, built on GitHub. Neither is started. In both, the danger is the
same:

- **On the web, everything saved belongs to one web address.** A new address
  starts empty.
- **On Android, everything saved belongs to one signing key.** An app with
  another key cannot update Lit, and removing Lit first erases everything.

So one piece of work comes before either move: a way to carry a family's things.

## Until then

- The web app is at `https://evan-wise.github.io/lit/`. Treat it as a trial, and
  tell families who try it that the address will change.
- **Do not set a custom domain on this repository's Pages.** GitHub would send
  everyone from the old address to the new one, and the old page, the only one
  that can read what was saved, would no longer open.
- Do not rename the repository or the account. That changes the address too.
- Every Pages site of the same account shares one store in the browser, and
  could read what Lit saved. Publish nothing there that you do not trust.
- Android builds are made by hand with `scripts/android.sh`, not on GitHub.

## 1. Carry a family's things

On the grown-ups' page, behind the PIN: **Save a copy** and **Bring a copy**.

- One file holds everything: the `lit-family`, `lit-progress…` and `lit-colour…`
  entries, and the recordings in the `lit-voice` database. It has a version
  number.
- The file is made on the device and stays with the family. Say on the screen
  that it holds the child's name, progress and any voice recordings.
- Bringing a copy checks the whole file before it changes anything, reads it
  with the same code that reads old saves, and asks before it replaces a family.
- A file that cannot be read says so. It must never look like an empty family.
- To find out: whether Android's web view lets the app save and open a file, or
  needs help from `MainActivity.kt`.

Done when: a test carries two children with recordings from one address to
another, an old save arrives whole, and a damaged file changes nothing. Try it
by hand on the Android phone too.

This is useful by itself: today a lost device means lost progress.

## 2. The web app to our own domain

Cloudflare is the likely host: it serves from the root of a domain, near the
visitor. Any host of plain files will do.

1. Register the domain. Choose the app's exact address, such as `app.` followed
   by the domain, and mean to keep it: every later change is this move again.
2. Publish there as well as to Pages, from the same tested commit. The new build
   leaves out `--base-path lit`, so run the browser tests on it too; they notice
   which one they are given. Give the job a token that can publish this one site
   and do nothing else, in a GitHub environment that only `main` can use.
3. Try it offline, on a phone, and with a copy carried over by file.
4. Add **Move from the old address** to the new site. A grown-up presses it, the
   old site opens in a window of its own and asks for the PIN, and it hands the
   copy straight to the new page with `postMessage`. Both sides must name the
   other's exact address. Nothing passes through a server. Where a browser
   blocks this, the file still works.
5. Only then, show a notice on the old site's grown-ups' page and at its setup.
   The old site keeps working, and deletes nothing.
6. After a month without trouble, let the old site only move families, not start
   new ones. Keep it for at least a year, as a family may return after a long
   break.

**Going back:** until step 6 both sites work, and the old one still has
everything it had. Progress made since on the new one can be carried back by
file.

## 3. Android builds on GitHub

1. Do part 1, and get a build that has it onto every phone with a trial build,
   using today's key.
2. Join Google Play with Play App Signing. Google then holds the key that phones
   check, and GitHub needs only an upload key, which can be replaced if it
   leaks. Make both new. **Today's key never goes to GitHub.**
3. Check that the store will take the app: a store build (`.aab`) signed for
   release, a version number that goes up with each one, the Android version the
   store then asks for, and its rules for apps for children. Lit has only made
   debug builds so far.
4. Add a job that builds on every pull request, with a throwaway key and no
   secrets. It shows only that the app still builds. Never hand out its APK.
5. Add a release job that runs only for tags such as `v1.2.0`:
   - in an `android-release` environment that waits for Evan's approval, and
     holds the upload key as a secret
   - without caches that pull requests can write to
   - signing in to Google with GitHub's short-lived tokens, not a stored key
   - publishing to internal testing first; a person moves it on from there
6. For each phone with a trial build, in this order:
   1. Save a copy, and get the file off the phone.
   2. Open that file in the web app, and see the right children and progress.
   3. Only then remove the trial build and install the one from the store.
   4. Bring the copy, and check it again before deleting the file.

**Going back:** the store's app cannot be replaced by a trial build without
removing it, so save a copy first in that direction too.

## To decide

Each has an issue labelled
[`Human`](https://github.com/evan-wise/lit/issues?q=is%3Aissue+label%3AHuman).

- The domain.
- Whether anyone but Evan's family gets Android trial builds before the store.
  Each one is another phone to move by hand.
