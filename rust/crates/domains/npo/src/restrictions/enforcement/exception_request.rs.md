<!-- Exception Request evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns exception request for npo. The pinned owner design declares `src/restrictions/enforcement/exception_request.rs` at line 650.

# Does not own

This file does not own custody, payment initiation, independent assurance, accounting recognition or ledger posting.

# Invariants

Planned module, absent at the pin. NPO-DESIGN.md line 650 specifies src/restrictions/enforcement/exception_request.rs. Required behavior: Record exception request without bypassing restriction while owner evaluation is pending.

# Integration

~~~text
authorized grant, gift, terms or fund evidence
   ↓
Exception Request evidence boundary
   ↓
authorized restricted-fund, grants or Accounting consumer
~~~

# Scalability

No semantic limit is imposed on authorized historical records or native-currency evidence. Use stable pagination and configurable budgets.

# Determinism

Freeze exact scope, record versions, date basis, currency, policy and witness identities. Replay at the original cut.

# Resource safety

Use Safe Rust. Bound work and allocations by execution budgets, maintain checkpoints and release transient resources on cancellation.

# Errors

Distinguish invalid, missing, unauthorized, conflicting, unsupported, stale and unknown outcomes. Never claim an unobserved financial effect.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Use a school-only restricted gift for an unrelated programme with a board approval. Expected: Refuse ineligible expenditure; no fund or journal mutation. At the exception request boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Record exception request without bypassing restriction while owner evaluation is pending. Compare source result, not an inferred write.
