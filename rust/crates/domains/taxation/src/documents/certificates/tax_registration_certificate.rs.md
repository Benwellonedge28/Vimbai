<!-- Taxation tax registration certificate contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax registration certificate contract for Taxation `documents/certificates`. The planned target `src/documents/certificates/tax_registration_certificate.rs` appears in the pinned master at source line 2280.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Keep tax registration certificate exact under approved basis, edition and source, and return explicit missing or undefined status; never insert a default amount or unknown rate.

# Integration

~~~text
qualified tax computation and authorized policy context
   ↓
Taxation tax registration certificate contract
   ↓
prepared forms and independently verified authority evidence
~~~

# Scalability

No semantic limit is imposed on eligible tax registration certificate work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 10 return passes schema validation and receives a transport ACK. It remains acknowledged but not accepted, paid or posted without distinct qualified evidence. Separate synthetic fixture: Compare an explicit exact zero tax registration certificate from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
