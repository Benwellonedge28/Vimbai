<!-- Qualify hierarchy identity in departmental hierarchy; planned design only, no implementation claimed. -->

# Ownership

This file owns hierarchy identity administrative evidence status, stable source links and retained decisions in departmental hierarchy.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Use stable projection identity and canonical organization relation; no label-only join. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped hierarchy source references
   ↓
Qualify hierarchy identity in departmental hierarchy
   ↓
Authorized departmental hierarchy reviewer
~~~

# Scalability

Page by the stable hierarchy identity identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior hierarchy identity readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-07: Reparent department under one of its descendants. Expected: Reject cycle with no mutation, preserving earlier hierarchy and historical reports. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 D136-D, verify the exact hierarchy identity evidence and independent status. **Compatibility and cutover (NotRun).** Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation.
