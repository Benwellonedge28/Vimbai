<!-- Src Integration Payroll interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `labour_cost_reference.rs`, `personnel_reference.rs`, `reconciliation.rs`, `workforce_assignment.rs`. The pinned owner design declares `src/integration/payroll/mod.rs` at line 2568.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`labour_cost_reference`, `personnel_reference`, `reconciliation`, `workforce_assignment`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `labour_cost_reference.rs`, `personnel_reference.rs`, `reconciliation.rs`, `workforce_assignment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Payroll and HR owners
   ↓
Src Integration Payroll interface composition
   ↓
Departmental workforce views
~~~

# Scalability

No semantic limit is imposed on valid integration/payroll records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owning record revision and independently confirmed operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use safe ports and bounded owner waits; never hold a lock while waiting for authority. Recover by original command identity.

# Errors

Use typed outcomes for OwnerUnavailable / EvidenceMissing / ScopeMismatch / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `person_ref`, `run_ref`, `period`, `scope`, `classified_amount`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Owner boundaries (NotRun). For a fulfilled internal service of 6 accepted units at USD2.50, produce eligible draft USD15.00 only. Accounting approval plus a draft journal is not posting. Approved stock request, dispatch, physical acceptance, Costing aggregation and financial commitment each require their own evidence. Supplying correct numbers from a different Book cannot qualify. For this module, compare closure over `labour_cost_reference.rs`, `personnel_reference.rs`, `reconciliation.rs`, `workforce_assignment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
