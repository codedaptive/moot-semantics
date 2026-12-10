# EideticLib changelog

- 2026-10-16 — first-capture-warmup: EideticLib.warm() in both ports pays LatticeLib's one-time FDC load before the first capture; SPEC/INTERFACE 1.8.0.
- 2026-10-16 — first-capture-warmup: Swift warm() also loads the word-class table, as Rust does; SPEC/INTERFACE 1.8.1.
- 2026-10-16 — comment-review-1016: comments in Sources, Tests and rust match current behaviour.
- 2026-10-16 — eideticlib-tidy: test renames (scored-anchor files, segmenter pair, no-match and anchor-shape tests), unreachable Rust segmenter backstop removed, UDC-era tools/ deleted; SPEC/INTERFACE 1.8.2. Code-state vectors now also assert classifyLatticeCode / classify_lattice_code per SPEC B-5 (well-formed code gives the vector state, a grammar failure gives malformed).
- 2026-10-17 — eidetic-content-lookup: Swift lookup(_:recordNovel:) and lookup(_:contentKind:recordNovel:) and Rust lookup_no_record removed; the content-kind lookup is the only non-recording form; SPEC/INTERFACE 2.0.0 (major: public functions removed).
- 2026-10-24 — test-migration-EideticLib: the four Rust integration-test files in EideticLib now build and run as one program, so a change relinks one program instead of four; the same 55 Rust and 90 Swift tests pass, and the 16 Swift tests over 5 s carry a reason (they wait on LatticeLib's one-time FDC bundle load). Test-only, no SPEC or INTERFACE change.
- 2026-10-24 — eidetic-docs-sync: EideticLib's README, install and contributing guides now describe the FDC lookup through LatticeLib, its real public surface and dependencies, and building through make, instead of the old UDC gazetteer; licence text unchanged under the licence freeze.
- 2026-10-24 — eidetic-vector-name (K-492): the description in EideticLib's word-class test vectors now names the function they test and the one test suite that reads them; test data only.
- 2026-10-29 — eidetic-comment-sweep: EideticLib's code comments in both ports are corrected to describe what the code does today; no behaviour change.
- 2026-10-29 — eidetic-word-class-vectors-rust: EideticLib's Rust port now checks the shared word-class vectors as the Swift port does, with matching test names.
