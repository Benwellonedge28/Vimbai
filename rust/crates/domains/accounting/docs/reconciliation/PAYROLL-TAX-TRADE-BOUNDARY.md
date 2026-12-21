# Payroll Tax Trade Boundary

Batch 013. Pinned repository commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2400 characters of each design, not complete review. Proposed accounting-side boundary; no upstream modifications authorised.

## Payroll

Source: `rust/crates/domains/payroll/PAYROLL-DESIGN.md`, blob `47c06a56f7e0927b66106b750a06b727830d8f19`, next offset 2401.

- Domain authority: Approved payroll results and payroll administration.
- Accounting authority: Expense, accrual and liability recognition.
- Candidate accounting migration surfaces: payroll.
- Required evidence: Run ID, revision, approved gross and deductions. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Taxation

Source: `rust/crates/domains/taxation/TAXATION-DESIGN.md`, blob `5bdce5413d029717917a7c29f3d563e775143573`, next offset 2401.

- Domain authority: Tax determination and statutory obligations.
- Accounting authority: Current/deferred tax recognition and disclosure.
- Candidate accounting migration surfaces: tax, taxes, tax_ledger.
- Required evidence: Assessment, rule version, tax basis and effective date. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Receivables

Source: `rust/crates/domains/receivables/RECEIVABLES-DESIGN.md`, blob `eb4f0caa874204c02107e1d60c26ed81f15d1dd4`, next offset 2401.

- Domain authority: Debtor administration, collection and settlement allocation.
- Accounting authority: Recognition, impairment policy and write-off.
- Candidate accounting migration surfaces: aged_receivables, bad_debts, doubtful_debts.
- Required evidence: Claim, settlement allocation, credit evidence. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Payables

Source: `rust/crates/domains/payables/PAYABLES-DESIGN.md`, blob `7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1`, next offset 2401.

- Domain authority: Creditor administration and expense claims.
- Accounting authority: Payable recognition, accrual and derecognition.
- Candidate accounting migration surfaces: aged_payables, expenses.
- Required evidence: Obligation, approval, settlement allocation. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Shared constraints

Use Common design contracts for types and generic mathematics, and only admitted Calculations compositions. No local fallback. Domain-specific examples do not imply hardcoded consumer routing. Ledger Services owns ledger reconciliation operations; Accounting owns accounting discrepancy treatment. Domain reconciliation of operational facts remains with its domain.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns named authority boundary between Payroll, Accounting and effective tax policy. The original design below is preserved from the repository.

# Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

# Invariants

Observed pinned source `rust/crates/domains/accounting/src/payroll.rs:351` (`pub fn list_runs<G: Graph + ?Sized>(`): The Accounting payroll module provides a payroll run listing entry point independent from other owner services.

Revision 23 source observation at 2187ba166dcc (blob 487063f83cba11ba6f26ffcf4074d4475a9e72eb): The prior notes distinguish approved assessment from Accounting interpretation.

Proposed protected behavior: Payroll withholding creates a separately evidenced liability, not a filing or remittance. Likewise, trade invoices and duty assessments have independent legal and economic subjects; do not infer assessed basis from a journal total. Require typed scope and verified policy, cut and owner receipt before protected treatment.

Revision 19, source observation at 2187ba166dcc (Git blob 487063f83cba11ba6f26ffcf4074d4475a9e72eb): The inherited note explicitly marks upstream overlap/API verification open.

Proposed protected behavior: Tax determination is an approved input, not something inferred from example rates, raw region text or a calculation result. Accounting accepts only verified rule version and scoped basis for treatment; it does not approve payroll or discharge tax obligations. Leave missing policy blocked; do not retrofit old reports when policy changes.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.

Reconciliation rule: Preserve payroll run identity and independently observed owner record references when exposing read-side reconciliation; missing tax or trade record evidence cannot be substituted by a payroll total.

# Integration

```text
scoped owner evidence
   ↓
rust/crates/domains/accounting/docs/reconciliation/PAYROLL-TAX-TRADE-BOUNDARY.md
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

# Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

# Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

# Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

# Serialization

Protected representation: Keep payroll source revision, regulatory assessment identity and accounting treatment separately versioned.

Protected representation: Keep legal entity, currency, effective date and input evidence, with no claim about a real jurisdiction’s current rates.

Keep typed scope, exact values and immutable evidence identifiers.

# Testing

File-specific proposed acceptance (NotRun): A mock payroll run lists total 100 and no independent tax/trade owner references; preserve payroll observation and mark both external comparisons unresolved.

Proposed acceptance IDs TX01, TX07, TX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PR13, PR16, PR18 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.


---

[Original pinned companion retained verbatim above.]