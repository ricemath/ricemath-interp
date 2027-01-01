# Methods of src/simd/mod.rs

## force_scalar

Stores the flag in a static `AtomicBool` with relaxed ordering. When it is true, the choice of the kernel (`avx2` and `neon` inside the module) says the vector kernel is not available, so the batch functions use the scalar kernel. It calculates nothing else. A definition. Because every vector kernel does the same operations in the same order as the scalar kernel, with no fused multiply-add, the flag does not change a result bit.

## batch_kernel

Returns a name: `"avx2"` when the feature `simd`, the feature `std`, an x86-64 processor with AVX2 and no forced scalar kernel are all true; otherwise `"neon"` when the feature `simd`, an aarch64 target and no forced scalar kernel are true; otherwise `"scalar"`. The AVX2 test is the run-time test of the standard library. A definition; it cannot fail.
