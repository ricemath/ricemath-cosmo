# Methods: config

## ConfigErrorKind::text
Calculates: the fixed English text of an error kind of the config reader.
Steps: one `match` on the kind with one constant text for each variant. No input check, no error.
Source: a definition of this repository (a table of texts).

## fraction
Calculates: the number `num / den` from two whole numbers.
Steps: return none when `den` is below 1, or when `den` or the size of `num` is above 2^53; else divide the two numbers as `f64`. Both are exact in `f64`, so the division rounds once.
Source: a definition of this repository.

## Settings::set_fraction
Calculates: sets a key of the settings to the number `num / den`.
Steps: compute `fraction(num, den)`; when it exists, call `Settings::set` with it; else return the error kind of an unknown key or of a bad number.
Source: a definition of this repository.
