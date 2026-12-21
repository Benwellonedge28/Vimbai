<!-- Src Accounting Integration Reporting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting module interfaces, including `disclosure_inputs.rs`, `employer_reporting.rs`, `government_reporting.rs`, `historical_reporting.rs`, `pension_plan_reporting.rs`. The pinned owner design declares `src/accounting_integration/reporting/mod.rs` at line 1678.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. Expose only mapped local interfaces: `disclosure_inputs.rs`, `employer_reporting.rs`, `government_reporting.rs`, `historical_reporting.rs`, `pension_plan_reporting.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `disclosure_inputs.rs`, `employer_reporting.rs`, `government_reporting.rs`, `historical_reporting.rs`, `pension_plan_reporting.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified fund or custody evidence and qualified domain facts
   ↓
Src Accounting Integration Reporting module boundary
   ↓
Accounting recognition and Ledger Services receipt intake
~~~

# Scalability

No semantic limit is imposed on eligible accounting integration / reporting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmountMismatch`, `ReceiptUnverified`, `PostingOutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled. In a synthetic composition fixture, import each previously qualified child (`disclosure_inputs.rs`, `employer_reporting.rs`, `government_reporting.rs`, `historical_reporting.rs`, `pension_plan_reporting.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
