# Tax module and JSON compatibility

Pinned source: [rust/crates/calculations/tax/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/lib.rs). Git blob `bddcbaf4f2b5979908e85d0b45f60d4783019b32`.

**Observed at the pin.** Exports modules and wrappers for filings, returns, calculation, provision, transfer pricing and compliance.

**Implementation and preservation contract.** Preserve dispatch and error shape; code export does not prove HTTP mounting, filing, posting or funds movement.

**Acceptance and floor.** Compare each wrapper to direct valid and malformed input cases.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
