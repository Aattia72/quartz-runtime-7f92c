# Sparrow in HPFN

Upstream https://github.com/JeroenGar/sparrow

Revision `6186a79ecc33ba74a4b559b74eb68910c830e073` (MIT, unchanged `LICENSE`).

All search changes are opt-in and default to upstream behaviour.

- `Cargo.toml` keeps the library and inlines upstream package and dependency
  values. HPFN owns the workspace and profiles. The CLI and unused
  `test-case` dev dependency are omitted.
- `src/config.rs` adds `SplitMode`, `split_mode` (Random) and
  `stall_handoff` (None).
- `src/optimizer/compress.rs` adds golden split positions from one random
  offset per phase and tests the sequence, bounds and upstream random draws.
- `src/optimizer/explore.rs` stalls only after feasibility, saves same-width seed repairs and resets the clock on equal or narrower feasible widths.
- Exploration stall timing and budget transfer share the start instant taken before the exploration timeout is set.
- Only a kill before a known deadline skips compression. An expired or absent deadline preserves the phase transition.
- `src/optimizer/mod.rs` transfers unused exploration time to both the
  compression timeout and shrink schedule, respects early termination
  and tests the budget calculation.
- `VENDORED.md` records provenance and local changes.

In the HPFN root, `Cargo.toml` and `Cargo.lock` select this local package.
`src/engine.rs` parses and tests `HPFN_CMPR_SPLIT`, `HPFN_EXPL_HANDOFF`,
`HPFN_SIMPL_TOL`, `HPFN_SAMPLES` and `HPFN_STRIKES`. Targeted race jobs
bypass these overrides.
