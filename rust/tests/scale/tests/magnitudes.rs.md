# Exact large-number scale tests

Pinned source: [rust/tests/scale/tests/magnitudes.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/scale/tests/magnitudes.rs). Git blob `4bed04b8bf5babd08b9f29bdbabf18c1990febd7`.

**Observed at the pin.** Tests 40-digit store round-trip, 10,000 30-digit sums, exact journal balance and 1,000-part allocation conservation.

**Implementation and preservation contract.** Keep string/decimal evidence and no float conversion; not proof of unlimited resources or all adapters.

**Acceptance and floor.** Verify exact preserved strings, conservation and neither lost cent nor imbalanced residual at the named scale.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).
