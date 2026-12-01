---
egui-pop-api: patch
egui-pop-test: patch
---

A dialog's buttons can take one order in a whole context, over the platform's (`ButtonOrder::pin`, `ButtonOrder::of`): a test pins it, and its pictures and keyboard walks are the same on Windows and under KDE as elsewhere. The in-app picker writes a path without a drive (a `MemoryFs`'s, as `/demo/Photos`) with `/` on every system, in the folder's readout and as the root's crumb, where Windows showed `\`. On Windows and macOS the test kit's shared wgpu device no longer tries Vulkan alone first: its caught failure, "No adapter found", no longer shows in every failing test's output.
