# Design

Follows my global design guide. This file records only what is specific to this product.

- **Product and user:** a study timer beside the work of a student, seen from the corner of an eye.
- **The one thing each main screen must do:** the widget shows the time left. The room starts a session. The cover
  says no.
- **Character in three words:** round, warm, drowsy.
- **Leading signature:** a cat in its bed, in a room that fills up as rounds are finished.

## Tokens

| Token | Value | Why |
| --- | --- | --- |
| Colours | cocoa ink, cream, pink, berry, honey (`src/theme.rs`) | Taken from the buttons of the art |
| Wall | pistachio, sky, blush, butter | Paint someone chose |
| Typeface | Jersey 25 for numbers and titles, Gabarito for text | Pixelify Sans was tried: its 5 and 8 cannot be told apart |

## Components and patterns

- Round, thick shapes with a cocoa outline. Buttons have a lip and sink when pressed.
- Art is shown only at whole multiples of its pixels in the room.
- Daylight when idle or in a break, lamps out in focus. The change is how someone notices the phase.
- The cat is Mochi in ginger, white or black. It dozes in its box in focus and hops in during a break.
- No picture, icon or animation is drawn here. Walls and floor are flat fills; everything else comes from `assets/`.

## Decisions

| Date | Decision | Why |
| --- | --- | --- |
| 2026-12-28 | Eight frames a second | Enough for pixels, and quiet on a battery |
