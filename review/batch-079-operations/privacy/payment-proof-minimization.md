# Payment proof minimization

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-079-REIMBURSEMENT-HANDOFF.md) · [Source trace](../../BATCH-079-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** MatchRef ApplicationReceipt Audience

**Decision / exact output:** Employee sees posted30 and open15 but unrelated banking details remain private

**Qualification and no-effect condition:** Missing grant suppresses protected evidence

**Legacy compatibility:** Preserve attachment and claim identities. New redaction and approval evidence does not assert existing document implementation has these behaviors.

## Acceptance cases

### B079-privacy-payment-proof-minimization-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B079-privacy-payment-proof-minimization-02: scope

Change the Book, employee or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B079-privacy-payment-proof-minimization-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B079-privacy-payment-proof-minimization-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B079-privacy-payment-proof-minimization-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B079-privacy-payment-proof-minimization-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B079-privacy-payment-proof-minimization-07: exact-replay

Repeat identical identity and digest; no new effect.

### B079-privacy-payment-proof-minimization-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B079-privacy-payment-proof-minimization-09: interleaving

Race a claim revision, posting or allocation; prove exactly one eligible mutation or a stable read.

### B079-privacy-payment-proof-minimization-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B079-privacy-payment-proof-minimization-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B079-privacy-payment-proof-minimization-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, approval, observation or report. Posting operations are limited to their declared journal.
