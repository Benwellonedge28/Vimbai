<!-- Accounting tax classification; planned design only, no implementation claimed. -->

# Ownership

This file owns the `tax_accounting/tax_classification` Accounting contract for the tax accounting and reconciliation. Planned source: `rust/crates/domains/accounting/src/tax_accounting/tax_classification.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Bind approved tax kind, jurisdiction and rule edition; preserve ambiguous or unsupported classifications. Group qualification: Calculated amount does not prove filed, accepted or settled.

# Integration

~~~text
approved Taxation inputs and document/authority observations
   ↓
Accounting tax classification
   ↓
tax accounting and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible scoped `tax_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry TaxPeriod, RuleEdition, RecognizedAmount, ExternalStatus with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-06: Given: Tax calculation returns USD 30, filing authority has not accepted a submission, and a USD 30 provider observation exists. Expected: Report calculation, filing, settlement verification and ledger application separately. Neither early event can be promoted. Confirm the tax classification outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `tax_accounting/tax_classification.rs`. Tested by `two_candidates_stay_ambiguous`.
