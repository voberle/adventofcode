# Day 3: [Foggy Forest](https://adventofcode.com/2026/day/3)

## Part 1

Turned out relatively easy to go through all top-left corners, then top-right ones and check if there is a corresponding bottom border.

## Part 2

Not so different from part 1, we just check for all top-left corners, all possible rotated squares. We limit to 90 degrees rotation, to avoid double-counting some squares.
