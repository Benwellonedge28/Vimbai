# Atomic posting correlation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-079-REIMBURSEMENT-HANDOFF.md) · [Source trace](../../BATCH-079-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** JournalOpId ClaimRevision DurableReceipt

**Decision / exact output:** Resolve journal and index update against one authoritative receipt

**Qualification and no-effect condition:** Index lag never triggers duplicate journal

**Legacy compatibility:** The pinned approval helper updates claim fields and returns a narrow response. Do not use it as evidence of debit, credit or durable journal.

## Acceptance cases

### B079-posting-atomic-posting-correlation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B079-posting-atomic-posting-correlation-02: scope

Change the Book, employee or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B079-posting-atomic-posting-correlation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B079-posting-atomic-posting-correlation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B079-posting-atomic-posting-correlation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B079-posting-atomic-posting-correlation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B079-posting-atomic-posting-correlation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B079-posting-atomic-posting-correlation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B079-posting-atomic-posting-correlation-09: interleaving

Race a claim revision, posting or allocation; prove exactly one eligible mutation or a stable read.

### B079-posting-atomic-posting-correlation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B079-posting-atomic-posting-correlation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B079-posting-atomic-posting-correlation-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, approval, observation or report. Posting operations are limited to their declared journal.
