# Handle multiple same amount candidates

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-058-PAYROLL-CORRECTIONS-HANDOFF.md) · [Source trace](../../BATCH-058-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [INTEGRATIONS-DESIGN.md](../../../rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md)

**Typed input / prestate:** ScopedPayableSet, PostedDebit, MatchingPolicyRev

**Decision / exact output:** Ambiguous pending with candidate refs

**Qualification and no-effect condition:** No first match by date or amount

**Legacy compatibility:** Retain deterministic older result separately

## Acceptance cases

### B058-pay-handle-multiple-same-amount-candidates-01: control

Run the specific typed contract at its approved named cut. Check both exact amounts and evidence statuses.

### B058-pay-handle-multiple-same-amount-candidates-02: scope-substitution

Replace one tenant, Book, pay group, employee, currency, funding account or period while preserving visible amounts or labels. Verify no unauthorized effect or disclosure.

### B058-pay-handle-multiple-same-amount-candidates-03: proof-substitution

Use a draft, approval, provider notice, generated document, transport ACK or posting reference in place of the required proof. Keep owner statuses independent.

### B058-pay-handle-multiple-same-amount-candidates-04: exactness-and-boundary

Test missing versus zero, wrong sign, and one minor unit above the authorized amount when applicable. Do not clip or aggregate incompatible evidence.

### B058-pay-handle-multiple-same-amount-candidates-05: idempotency

Replay one unchanged scoped semantic key then change its digest; show no second entry, payout match or published successor.

### B058-pay-handle-multiple-same-amount-candidates-06: cut-and-concurrency

Interleave approval, correction or reconciliation at the same cut, then exercise the closed-cut branch. Verify prior cuts remain reproducible.

### B058-pay-handle-multiple-same-amount-candidates-07: unknown-outcome

Interrupt before and after possible durable mutation. Look up the original identity, never replay through another owner or substitute a new identity.

### B058-pay-handle-multiple-same-amount-candidates-08: compatibility

Check retained legacy IDs and shape against the pinned or quarantined historical record; never turn a legacy label into stronger evidence.

### B058-pay-handle-multiple-same-amount-candidates-09: privacy-and-no-transfer

Assert no unnecessary employee details in denied responses, logs or export; no external transfer, remittance or outreach due to these records.
