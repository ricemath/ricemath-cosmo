# Methods: config

## ConfigErrorKind::text
Calculates: the fixed English text of an error kind of the config reader.
Steps: one `match` on the kind with one constant text for each variant. No input check, no error.
Source: a definition of this repository (a table of texts).

## fraction
Calculates: the exact f64 value of the fraction num/den, or none when the input is out of range.
Steps: return none when den is below 1, or den or the size of num is above 2^53. Else divide the two integers, which are exact in f64, in one division.
Source: a definition of this repository (one correctly rounded division).

## Settings::set_fraction
Calculates: sets a key to the value of the fraction num/den.
Steps: call `fraction` on num and den; on none return a config error; else store the value under the key.
Source: a definition of this repository.
