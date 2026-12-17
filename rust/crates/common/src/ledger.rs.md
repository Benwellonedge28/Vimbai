# Exact subsidiary balance replay

Pinned source: [rust/crates/common/src/ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/ledger.rs). Git blob `59a910da33250918945d6c4d50e9ce5c8f9facb4`.

**Observed at the pin.** replayed_balances walks caller-ordered rows, obtains direction via caller function, and returns parties in first movement order; nonmoving entries add no party.

**Implementation and preservation contract.** Preserve exact Money accumulation and order. No interpretation of transaction kind, persistence, completeness or posting authority in replay itself.

**Acceptance and floor.** Use debit then credit same party, no-movement party, exact long decimal inputs and alternating first-seen parties.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Replay completeness and original ordering

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `59a910da33250918945d6c4d50e9ce5c8f9facb4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common provides arithmetic; party subledger owns movement taxonomy and qualified source cut.

**Typed input and preconditions:** BookScope, PartyId, sorted immutable EntryId plus Sequence, MovementVersion, exact Money and completeness evidence.

**Required result:** Apply each unique record once, explicit non-movement retained for audit; report scoped totals plus input digest and verified coverage watermark. Consume posting receipts independently if claiming ledger effects.

**Failure/no-effect boundary:** Pinned replay helper defaults malformed amounts to zero and may include blank parties for applicable directions; a protected replay must return Incomplete and withhold certified totals for malformed recognized movements.

**Acceptance cases (NotRun):**

- B103-07-A: Invoice 40 and applicable receipt 15 from same complete cut yield 25 under the supplied movement version.
- B103-07-B: Malformed applied receipt or missing party prevents certification; unrelated Book rows are not folded in; no extra posting.
