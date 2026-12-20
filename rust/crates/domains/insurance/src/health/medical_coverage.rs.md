<!-- Medical Coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns the medical coverage contract for Insurance `health`. The planned target `src/health/medical_coverage.rs` is declared in its pinned owner design, line 597.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. For medical coverage, pin the health record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
bound product edition and authorized event evidence
   ↓
Medical Coverage
   ↓
product-specific adjudication
~~~

# Scalability

No semantic limit is imposed on eligible medical coverage work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two conflicting observations straddle the bound parametric threshold. Preserve both and create no payable until the designated evidence owner resolves them. In the medical coverage projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
