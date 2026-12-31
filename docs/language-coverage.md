# Language coverage

Each language folder of this library should have the same functions as the C header. This page lists
the functions that a language cannot have, each with its technical reason. A function that is only
not written yet is not here: it is in `tools/language_gaps/LANGUAGE.txt`, and a check keeps that list from growing.
An empty table means that no language has a function that it cannot have.

| language | function | reason |
| --- | --- | --- |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

