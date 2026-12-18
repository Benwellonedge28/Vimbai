# Public ledger invariant fixtures

Pinned source: [rust/tests/financial-integrity/tests/invariants.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/financial-integrity/tests/invariants.rs). Git blob `cbfbea919eed734d6f3849186372a7358ddba946`.

**Observed at the pin.** Tests exact balance, lossless encoded amounts, immutability, mirror reversals and hash-chain tamper evidence, using MemoryGraph/public surface.

**Implementation and preservation contract.** Preserve tests and exact values. Memory backend results do not qualify durable Postgres, backup restore or runtime deployment.

**Acceptance and floor.** One precise imbalance flatly refused, a balanced but unencodable amount produces no writes, mirror reversal nets zero and altered line breaks proof.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 101 readiness rider: Candidate-exact evidence

[Review scope](../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `cbfbea919eed734d6f3849186372a7358ddba946`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Independent tests qualify their own backend and artifact, not every adapter.

**Typed input and preconditions:** SourcePin, TestTarget, BackendMode, ExactFixtureDigest, RuntimeReceipt.

**Required result:** Record invariant result per backend mode, including exact amounts, immutable journal and reversal/tamper checks.

**Failure/no-effect boundary:** Memory test pass cannot prove Postgres durability or archive/restore. Skipped runtime gate remains NotRun.

**Acceptance cases (NotRun):**

- B101-20-A: One-minor difference fails before persistence on exact supported profile.
- B101-20-B: Memory and configured database results stored with distinct receipt scopes.
