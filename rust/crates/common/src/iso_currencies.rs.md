# Table-backed currency metadata

Pinned source: [rust/crates/common/src/iso_currencies.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/iso_currencies.rs). Git blob `c16034b4a11abc8c199742f77ce7c98422919e23`.

**Observed at the pin.** IsoCurrency, ISO_4217, find and catalogue expose known names and decimal scales from repository data.

**Implementation and preservation contract.** Keep existing entries and metadata versions; table is not live FX, trade availability or an assertion of latest external standard.

**Acceptance and floor.** Check deterministic catalog output, known no/three-decimal entries and unknown-code handling.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Replay scale under catalog revision

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c16034b4a11abc8c199742f77ce7c98422919e23`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common currency catalog owns validated descriptors, not the history of business documents.

**Typed input and preconditions:** CatalogRevision, CurrencyCode, PriorDescriptorEvidence and migration mapping if changed.

**Required result:** Bind historical decoding to original validated catalog revision and declared minor units. A new catalog build governs newly admitted records only under explicit activation.

**Failure/no-effect boundary:** Missing historic descriptor blocks exact readback or routes to preserved legacy view; a new catalog cannot silently reinterpret integers.

**Acceptance cases (NotRun):**

- B103-05-A: A stored JPY quantity 123 at scale 0 remains 123 after a new catalog build.
- B103-05-B: An archived amount marked USD but lacking original revision and scale is unqualified until mapped with evidence, not guessed.
