# Reject deduction-as-remittance inference

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-058-PAYROLL-CORRECTIONS-HANDOFF.md) · [Source trace](../../BATCH-058-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md)

**Typed input / prestate:** WithholdingPayableRef, ConfiguredDeductionFact, RemittanceEvidenceStatus

**Decision / exact output:** Deduction liability remains until separately qualified evidence

**Qualification and no-effect condition:** No remittance action or payment claim

**Legacy compatibility:** Historical deductions retained

## Acceptance cases

### B058-acct-reject-deduction-as-remittance-inference-01: control

Run the specific typed contract at its approved named cut. Check both exact amounts and evidence statuses.

### B058-acct-reject-deduction-as-remittance-inference-02: scope-substitution

Replace one tenant, Book, pay group, employee, currency, funding account or period while preserving visible amounts or labels. Verify no unauthorized effect or disclosure.

### B058-acct-reject-deduction-as-remittance-inference-03: proof-substitution

Use a draft, approval, provider notice, generated document, transport ACK or posting reference in place of the required proof. Keep owner statuses independent.

### B058-acct-reject-deduction-as-remittance-inference-04: exactness-and-boundary

Test missing versus zero, wrong sign, and one minor unit above the authorized amount when applicable. Do not clip or aggregate incompatible evidence.

### B058-acct-reject-deduction-as-remittance-inference-05: idempotency

Replay one unchanged scoped semantic key then change its digest; show no second entry, payout match or published successor.

### B058-acct-reject-deduction-as-remittance-inference-06: cut-and-concurrency

Interleave approval, correction or reconciliation at the same cut, then exercise the closed-cut branch. Verify prior cuts remain reproducible.

### B058-acct-reject-deduction-as-remittance-inference-07: unknown-outcome

Interrupt before and after possible durable mutation. Look up the original identity, never replay through another owner or substitute a new identity.

### B058-acct-reject-deduction-as-remittance-inference-08: compatibility

Check retained legacy IDs and shape against the pinned or quarantined historical record; never turn a legacy label into stronger evidence.

### B058-acct-reject-deduction-as-remittance-inference-09: privacy-and-no-transfer

Assert no unnecessary employee details in denied responses, logs or export; no external transfer, remittance or outreach due to these records.
