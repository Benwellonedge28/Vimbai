# Seeded double-entry properties

Pinned source: [rust/tests/financial-integrity/tests/properties.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/financial-integrity/tests/properties.rs). Git blob `f436571a50666b7455dbf7645d4b60b69bc5ce68`.

**Observed at the pin.** Local xorshift generator creates Money movements; tests balanced and mirrored entries, every generated imbalance and float/exact door boundaries.

**Implementation and preservation contract.** Retain machine-independent seeded reproducibility and explicit no-plug mirrored control. Sampled tests not a formal proof of all adapters.

**Acceptance and floor.** Replay failing seed; test huge exact amount, deliberately imbalanced movement and documented float boundary.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
