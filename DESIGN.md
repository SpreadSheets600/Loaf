# Design

Follows my global design guide. This file records only what is specific to this product.

- **Product and user:** a study timer beside the work of a student, seen from the corner of an eye.
- **The one thing each main screen must do:** the widget shows the time left. The room starts a session. The cover
  says no.
- **Character in three words:** warm, drowsy, stubborn.
- **Leading signature:** a window sill in pixels. The sky moves from dusk through night to sunrise as a round goes by.

## Tokens

| Token | Value | Why |
| --- | --- | --- |
| `--hue` | pistachio 142, sky 225, blush 18, butter 92 | The wall someone chose. Every surface derives from it |
| `--px` | 3px | One pixel of the art. Borders and corners use it too |
| `--action` | tomato by day, butter in focus | Tomato would glare at night |
| Typeface | Jersey 25 for numbers and titles, Gabarito for text | Pixelify Sans was tried: its 5 and 8 cannot be told apart |

## Components and patterns

- Day palette when idle or in a break, night palette in focus. The change is how someone notices the phase.
- Tabs are drawers under the sill. Buttons have a side and sink when pressed.
- The cat is asleep in focus, sits in a break and glares at a stray. The tree grows with the session.
- The cat is a kitten: a head as wide as the body, large eyes set low and far apart, a small nose and mouth, pink cheeks.

## Exceptions to the global guide

- Square corners and hard borders everywhere, because of the pixels.

## Decisions

| Date | Decision | Why |
| --- | --- | --- |
| 2026-12-28 | Eight frames a second | Enough for pixels, and quiet on a battery |
