# Performance

The Phase 2 software renderer is implemented, but no benchmark measurements
have been recorded yet. The product targets remain a usable cold start below
300 ms, under 16 ms typing latency for files up to 5 MiB, low idle CPU, and
smooth visible-line scrolling for large files.

Framebuffer allocation is capped at 256 MiB. The Windows presenter currently
converts the framebuffer to a temporary BGRX buffer for each present call;
performance impact has not been measured. The render benchmark remains a
scaffold.

Benchmarks use `std::time` without a third-party harness. Record machine,
toolchain, build mode, workload, and measured result before claiming a target.
The regression budget and results will be established after the corresponding
subsystems exist.

Phase 12 adds bounded parser/config/process sizes and mutation tests, but no
performance benchmark result has been recorded. Cold-start, typing, idle CPU,
and large-file scrolling targets remain the release acceptance criteria.
