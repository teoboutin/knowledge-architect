---
kind: opportunity
---
# `--replace` cannot take the second of two equal texts

`--replace` refuses a text that occurs more than once. Replacing all of them would be another mutation, and
taking the first would be a guess. The author often knows which one they mean and has no way to say it.

## How often

It is the refusal met most, 36 calls in this project from 24 November to 24 December 2026. In most of them more of the surrounding text made it
unique. It did not on 12 November 2026, when two declarations differed only three lines away. The session wrote two patches by hand. Since
then the refusal prints the lines on which the text starts.

## Lead

An option such as `--line <n>` or `--occurrence <n>` beside `--replace`. A line number can be read
from the refusal. A stored mutation could not rely on either for long.
