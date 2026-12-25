# The seam rule of the uncertainty functions

A seam is a place where a formula changes: a clamp, a table row, a regime or an absolute value.
`src/uncertain.rs` has one function for the rule, `seam_rule`. Each seam of a function gives it the sides
of the seam.

The rule, with u the standard deviation of the output and s the step of the value at the seam. Both are
calculated at run time.

1. When the interval of an input reaches a seam, the code calculates the gradient on each side. For
   several near seams it does this for each combination of sides. It takes the combination with the
   largest standard deviation.
2. If s is at most 0.01 u, the seam is a corner. The result adds s to the standard deviation. The
   gradient is scaled by (u + s) / u, so a correlated calculation after this one gets the same deviation.
3. If s is above 0.01 u, the seam is a jump. Only the outputs that this seam changes are not available.
   The other outputs of the same call keep their values.

Far from a seam the result does not change by a bit, and plain calls do not change.

Where it is used: `transfer_eh98` and `transfer_eh98_nowiggle` (the switch of `sin(x)/x` to 1 at
`x = 1e-8`, step about 1.7e-17 of the value, a corner).

Not done: the seams of the curvature factor (`|q| < 0.01`) and of `volume_factor` (`|v| = 4`) have a step
of 0 and about 2.7e-51. Added to the deviation, the step does not change one bit. The power-spectrum
functions (`sigma8` and the amplitude) keep their fixed step. The C, Go and other ports replay the
fixtures of the plain value and have no own seam code for this rule; none is changed. No reference row
changed.
