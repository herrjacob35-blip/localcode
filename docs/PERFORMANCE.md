# Performance

No performance measurements are meaningful yet: Phase 0 has no editor window,
renderer, buffer, or networking implementation. The product targets remain a
usable cold start below 300 ms, under 16 ms typing latency for files up to
5 MiB, low idle CPU, and smooth visible-line scrolling for large files.

Benchmarks use `std::time` without a third-party harness. Record machine,
toolchain, build mode, workload, and measured result before claiming a target.
The regression budget and results will be established after the corresponding
subsystems exist.
