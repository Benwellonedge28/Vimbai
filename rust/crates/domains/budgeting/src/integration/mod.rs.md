# Ownership

This file owns the integration module surface contract for Budgeting `integration`. The planned target `src/integration/mod.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at source line 2229.

Exact planned placement: [pinned master](../../BUDGETING-DESIGN.md) at source line 2229; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Expose declared child interfaces: `accounting/`, `actuarial/`, `analytics/`, `assets/`, `audit/`, `automation/`, `banking/`, `compliance/`, `costing/`, `environmental/`, `insurance/`, `intelligence/`, `inventory/`, `investment/`, `ledger/`, `liabilities/`, `monetization/`, `payroll/`, `pensions/`, `procurement/`, `reporting/`, `risk/`, `security/`, `tax/`, `treasury/`. Importing them does not authorize a mutation.

Reconciliation rule: The integration root exposes 25 distinct owner-local child module contracts as separately qualified references. Each consumer result retains child owner identity, evidence class and source edition; no aggregate status can stand for an independently supplied ledger, payment, budget or other owner outcome. Direct child contracts: `accounting/mod.rs`, `actuarial/mod.rs`, `analytics/mod.rs`, `assets/mod.rs`, `audit/mod.rs`, `automation/mod.rs`, `banking/mod.rs`, `compliance/mod.rs`, `costing/mod.rs`, `environmental/mod.rs`, `insurance/mod.rs`, `intelligence/mod.rs`, `inventory/mod.rs`, `investment/mod.rs`, `ledger/mod.rs`, `liabilities/mod.rs`, `monetization/mod.rs`, `payroll/mod.rs`, `pensions/mod.rs`, `procurement/mod.rs`, `reporting/mod.rs`, `risk/mod.rs`, `security/mod.rs`, `tax/mod.rs`, `treasury/mod.rs`.

# Integration

```text
approved scope, policy and source results
   ↓
integration module surface
   ↓
qualified control review and owner ports
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inert fixture receives two toy descriptors from Budgeting reporting and accounting child boundaries with separate owner IDs and source editions; list both identities and unchanged evidence classes with downstream journal/receipt fields absent. All 25 named child contract references resolve independently; importing this surface produces no effects.

Apply [J](../../BUDGETING-ACCEPTANCE-154.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
