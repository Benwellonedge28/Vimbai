# Shared SHA-256 digest

Pinned source: [rust/crates/common/src/hash.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/hash.rs). Git blob `d594ca880ce8314235789b428afc40426067b420`.

**Observed at the pin.** sha256_hex computes a canonical hexadecimal digest of provided bytes via one compression implementation with published vectors.

**Implementation and preservation contract.** Preserve byte-exact digest and do not treat unsalted digest as authentication or a signed receipt. No code changes in this pass.

**Acceptance and floor.** Published vectors including empty input and multi-block input; byte-change fixture changes digest.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
