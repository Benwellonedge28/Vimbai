<!-- Qualify internal charge identity in departmental internal charging; planned design only, no implementation claimed. -->

# Ownership

This file owns internal charge identity administrative evidence status, stable source links and retained decisions in departmental internal charging.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Use stable provider-beneficiary-service occurrence ID and durable operation digest. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped internal charging source references
   ↓
Qualify internal charge identity in departmental internal charging
   ↓
Authorized departmental internal charging reviewer
~~~

# Scalability

Page by the stable internal charge identity identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior internal charge identity readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-11: Lose response after the documented allocation journals and owner receipt commit. Expected: Recover by original operation identity without duplicate application. HD84-15 (NotRun): Approve an internal service bill but fail to produce qualified Accounting posting proof. Expected: Keep Approved separate from Posted, preserving unresolved confirmation. At Rev176 D136-D, verify the exact internal charge identity evidence and independent status. **Compatibility and cutover (NotRun).** Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation.
