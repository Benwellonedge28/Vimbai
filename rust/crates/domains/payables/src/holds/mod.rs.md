# Ownership

This file owns the holds module surface contract for Payables `holds`. The planned target `src/holds/mod.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at source line 1573.

Exact planned location: [pinned master](../../PAYABLES-DESIGN.md) line 1573; design only, not implementation or execution evidence.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Append immutable correction against original; do not overwrite issued bill, assume tax applicability or infer actual refund or penalty. Hold/dispute affects eligibility under policy, not a fictional reduction. Preserve date/currency and versioned treatment. Expose declared child interfaces: `compliance_hold.rs`, `contractual_hold.rs`, `dispute_hold.rs`, `documentation_hold.rs`, `duplicate_invoice_hold.rs`, `hold_approval_binding.rs`, `hold_history.rs`, `hold_reason.rs`, `hold_reference.rs`, `hold_release.rs`, `hold_scope.rs`, `security_hold.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: A hold record identifies the exact payable item and historical revision; a recorded hold does not settle the balance. Exact direct child contracts: `compliance_hold.rs`, `contractual_hold.rs`, `dispute_hold.rs`, `documentation_hold.rs`, `duplicate_invoice_hold.rs`, `hold_approval_binding.rs`, `hold_history.rs`, `hold_reason.rs`, `hold_reference.rs`, `hold_release.rs`, `hold_scope.rs`, `security_hold.rs`.

# Integration

```text
original issued document and independently approved changes
   ↓
holds module surface
   ↓
reviewed corrections and contractual timing
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible holds module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `OriginalMissing`, `EffectiveDateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `OriginalSourceRef`, `Revision`, `AdjustmentRef`, `Amount`, `Currency`, `EffectivePeriod`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic payable A has hold H1 and no settlement evidence; A remains outstanding with H1 separately labeled.

Apply [E](../../PAYABLES-ACCEPTANCE-159.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
