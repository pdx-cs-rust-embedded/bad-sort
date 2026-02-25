# bad-sort: insertion sort and selection sort in no_std Rust
Bart Massey 2026

This rust `no_std` lib crate provides the boring (not so bad
really) stable insertion sort and stable selection sort.
Note that `core::slice::sort_unstable()` is probably epic
faster on long slices.

## Motivation

Never, **ever** Bubble Sort. Insertion sort or selection
sort are inevitably both simpler and a constant factor
faster.

I refuse to even mention Bubble Sort when I teach
algorithms, because someone might remember it later. The
only use I know of it is to teach the connection between
local order and global order, and there are other ways I can
do that.

## License

This work is made available under the "Apache 2.0 or MIT
License". See the file `LICENSE.txt` in this distribution for
license terms.
