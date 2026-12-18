# Already posted correction replay

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-090-HUSTLE-PARTIAL-RETURN-HANDOFF.md) · [Source trace](../../BATCH-090-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** OriginalPostingOpId SameDigest CurrentReadGrant

**Decision / exact output:** Return original durable evidence without further legs

**Qualification and no-effect condition:** New data under same key conflicts

**Legacy compatibility:** Preserve existing Accounting and Ledger semantics; use independent correction operations only after owner approval.

## Acceptance cases

### B090-journal-already-posted-correction-replay-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B090-journal-already-posted-correction-replay-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B090-journal-already-posted-correction-replay-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B090-journal-already-posted-correction-replay-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B090-journal-already-posted-correction-replay-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B090-journal-already-posted-correction-replay-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B090-journal-already-posted-correction-replay-07: exact-replay

Repeat identical identity and digest; no new effect.

### B090-journal-already-posted-correction-replay-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B090-journal-already-posted-correction-replay-09: interleaving

Race competing return requests, period closure or application capacity; prove exactly one eligible mutation or a stable read.

### B090-journal-already-posted-correction-replay-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B090-journal-already-posted-correction-replay-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B090-journal-already-posted-correction-replay-12: owner-isolation

Assert no outbound payout or automatic cross-owner effect; authorize each physical and journal mutation independently.
