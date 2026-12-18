# Lost application outcome

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-090-HUSTLE-PARTIAL-RETURN-HANDOFF.md) · [Source trace](../../BATCH-090-SOURCE-TRACE.md).

**Scope and design owners:** [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md)

**Typed input / prestate:** ApplicationOpId OriginalEvidenceDigest

**Decision / exact output:** Resolve verified same scoped receipt or Unknown

**Qualification and no-effect condition:** No fresh-ID retry while unresolved

**Legacy compatibility:** Keep the legacy receivables replay path unchanged and do not reinterpret it as refund payable settlement.

## Acceptance cases

### B090-refund-lost-application-outcome-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B090-refund-lost-application-outcome-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B090-refund-lost-application-outcome-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B090-refund-lost-application-outcome-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B090-refund-lost-application-outcome-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B090-refund-lost-application-outcome-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B090-refund-lost-application-outcome-07: exact-replay

Repeat identical identity and digest; no new effect.

### B090-refund-lost-application-outcome-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B090-refund-lost-application-outcome-09: interleaving

Race competing return requests, period closure or application capacity; prove exactly one eligible mutation or a stable read.

### B090-refund-lost-application-outcome-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B090-refund-lost-application-outcome-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B090-refund-lost-application-outcome-12: owner-isolation

Assert no outbound payout or automatic cross-owner effect; authorize each physical and journal mutation independently.
