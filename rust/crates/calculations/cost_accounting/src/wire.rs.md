# Cost JSON compatibility facade

Pinned source: [rust/crates/calculations/cost_accounting/src/wire.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/wire.rs). Git blob `d7deb29b2f1f6cc6d43857dd127e7b8a9814d86a`.

**Observed at the pin.** Named adapters deserialize request fields/defaults and delegate ABC, throughput, production, standard, actual, prime and other modules.

**Implementation and preservation contract.** Preserve endpoint-specific wire/default/result/error shapes. No route or journal authority implied.

**Acceptance and floor.** Compare adapter to typed functions, omitted defaultable field vs wrong type, and representations of precision-sensitive values.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
