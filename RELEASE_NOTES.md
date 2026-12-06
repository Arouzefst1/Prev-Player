# Release notes

A release goes out by itself when a version that has no release yet lands on
`main` (see `.github/workflows/release.yml`). Its section here becomes the
release:

- the heading, `## <version> — <summary>`: the release title, and the line
  installed apps receive with the update;
- everything under it, up to the next `## `: the release's description.

Newest first.

## 1.6.2 — pause always responds, Watch online just streams, lossless screenshots

**Pause and play always respond.** A press could get lost on its way to the
player: the pause icon flashed, the video kept playing, and only restarting the
app fixed it. Every press now reaches the player and is checked, however fast
you press or whatever else is going on.

**Watch online just streams.** Watching a shared video no longer shows
"Downloading" because of an old or unrelated download with the same name, and
the Save button stays where it belongs. Downloads left from last time come back
paused instead of spinning on "starting…" forever, and when a saved video
finishes downloading it carries on from where you were.

**Screenshots.** Save the frame on screen with the new camera button, the
right-click menu, or the S key. It's a lossless PNG at the video's own
resolution, so zooming in stays sharp, with subtitles when they're showing. In
Settings › Screenshots, choose a folder (or keep the download folder) and turn
on a "Save image" button that appears while a video is paused.

This release installs itself quietly in the background for anyone on 1.5.2 or newer.

## 1.6.1 — switching videos, instant opening, audio thumbnails, smoother seek bar

**Switching videos just works.** Picking another video from the library while
one is playing always plays the new one, short or long. No more black screen
stuck on the previous video's time.

**Files open instantly.** Opening a file while another is playing starts it
straight away.

**Audio thumbnails.** Songs and other audio files show a music tile in the
library instead of a broken picture.

**A seek bar that keeps up.** Dragging along the bar, the knob, the preview and
a thin line to the bar stay right under your pointer, however fast you move.

This release installs itself quietly in the background for anyone on 1.5.2 or newer.
