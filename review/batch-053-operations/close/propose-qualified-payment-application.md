# Propose qualified payment application

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-053-SUPPLIER-PREPAYMENTS-HANDOFF.md) · [Source trace](../../BATCH-053-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md)

**Typed input / prestate:** USD4 independently evidenced and allocated to bill

**Decision / exact output:** Separate AP reduction with cash provenance

**Qualification and no-effect condition:** Do not reuse prior advance debit or duplicate cash journal

**Legacy compatibility:** Retain both source identities

## Acceptance cases

### B053-close-propose-qualified-payment-application-01: operation-control

Apply the exact relevant input and independently inspect the indicated output and forbidden effects.

### B053-close-propose-qualified-payment-application-02: wrong-source-role

Substitute equal-looking advance, supplier credit, cash or posting evidence for a different required owner output. Preserve independent facts without changing liability from the substitute.

### B053-close-propose-qualified-payment-application-03: competing-capacity

Consume part of the exact source or target concurrently, or advance its expected revision. Refuse stale application and do not overconsume, truncate or double-apply.

### B053-close-propose-qualified-payment-application-04: correction-not-transfer

Introduce a linked note revision, provider reversal or proposed application unwind without independent execution proof. Do not invent a reversal, create capacity from invalid source or move funds.

### B053-close-propose-qualified-payment-application-05: statement-cut

Move the decisive evidence after the frozen cut or treat it as later recorded with original effective time. Keep prior reproducible and qualify successor only under applicable rules.

### B053-close-propose-qualified-payment-application-06: same-number-wrong-scope

Substitute a valid independent record with same amount but wrong Book, supplier role, currency, provider account or document type. Reject unintended equivalence.

### B053-close-propose-qualified-payment-application-07: uncertain-original-result

Interrupt before commit and separately after possible commit prior to reply. Resolve exact original identity/digest; uncertain is not absent and must not reissue.

### B053-close-propose-qualified-payment-application-08: legacy-profile

Verify pinned creditor/statement shape separately while evaluating this new profile. Legacy tolerance, transport, bank clearing and periodic accrual logic cannot substitute exact proof.

### B053-close-propose-qualified-payment-application-09: negative-effects-and-restore

Re-read qualified historical state in isolated restore and independently inspect stock, journal, provider and notification surfaces where relevant. No duplicate applying, cash posting or fund instruction.
