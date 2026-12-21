<!-- Qualify responsibility centre verification in departmental verification; planned design only, no implementation claimed. -->

# Ownership

This file owns responsibility centre verification administrative evidence status, stable source links and retained decisions in departmental verification.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Verify current and historical dimensions without mistaking cost objects for authoritative ledger records. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped verification source references
   ↓
Qualify responsibility centre verification in departmental verification
   ↓
Authorized departmental verification reviewer
~~~

# Scalability

Page by the stable responsibility centre verification identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior responsibility centre verification readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `fixture_id`, `pin`, `scope`, `expected_outcome`, `observed_outcome`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-D, verify the exact responsibility centre verification evidence and independent status. **Compatibility and cutover (NotRun).** Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation.
