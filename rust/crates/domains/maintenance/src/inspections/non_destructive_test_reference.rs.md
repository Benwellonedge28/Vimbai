<!-- Maintenance non destructive test reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns non destructive test reference for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Link authorized external result and covered component revision, disclosing only allowed portions.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance non destructive test reference contract
   ↓
authorized technical, safety oversight or reporting consumer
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

**Proposed; NotRun.** MA80-06 (NotRun): Technician completes repair while inspector rejects the acceptance test. Expected: Keep completion evidence, block qualified release and retain defect/rework. MA80-16 (NotRun): Export a maintenance compliance report without individual operator credentials access. Expected: Disclose only authorized summary and coverage, not underlying private identities or credentials. Separate proposed negative fixture, NotRun: The report refers to revision 5 but review is for revision 6: keep old provenance, fail qualification for revision 6, and do not trigger a new test.
