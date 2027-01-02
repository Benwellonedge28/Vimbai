<!-- Accounting reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the `receivables/reconciliation` Accounting contract for the authorized collections or accounting reader. Planned source: `rust/crates/domains/accounting/src/receivables/reconciliation.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Match subledger and control record identities under compatible cuts; equal totals are not proof of complete mapping. Group qualification: Receipt observation and applied allocation are different.

# Integration

~~~text
recognized receivable and verified receipt facts
   ↓
Accounting reconciliation
   ↓
authorized collections or accounting reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `receivables` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry InvoiceEdition, ExactDue, AllocationRef, RecordedCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-01: Given: A USD 100 issued invoice receives USD 30 externally verified, but allocation is pending. Expected: Keep USD 100 due until committed allocation; afterwards return exactly USD 70 with original invoice and receipt retained. Confirm the reconciliation outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `receivables/reconciliation.rs`. Tested by `identities_not_totals`.
