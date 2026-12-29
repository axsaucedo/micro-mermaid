# Changelog

## Not released

- Flowcharts draw circles `(( ))`, hexagons `{{ }}` and boxes with a second line at both sides `[[ ]]`.

## 0.1.0 - 2026-12-28

First release.

- Reads flowcharts, sequence diagrams and state diagrams, a part of each. The README has the list.
- Gives back plain shapes with their places. It has no font: the caller says how large a line of text is, and draws the shapes.
- What it does not read is an error with its line. What cannot change the meaning is passed over and listed.
- An example that writes SVG.
