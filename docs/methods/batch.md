# Methods: batch

## batch_kernel
Calculates: the name of the lane kernel that the batch functions use.
Steps: with the feature `simd` the function returns `simd::kernel_name()`; without it, the text `scalar`. It has no input and no error.
Source: a definition of this repository (a helper that returns a name).
The functions `e_function_batch`, `inv_e_function_batch` and `hubble_parameter_batch` have the same method as the plain functions of `hubble`, run lane by lane.
