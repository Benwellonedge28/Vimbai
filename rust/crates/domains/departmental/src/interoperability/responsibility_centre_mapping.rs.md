<!-- Qualify responsibility centre mapping in departmental interoperability; planned design only, no implementation claimed. -->

# Ownership

This file owns responsibility centre mapping administrative evidence status, stable source links and retained decisions in departmental interoperability.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep centre kind and assigned dimension separate where external categories differ. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped interoperability source references
   ↓
Qualify responsibility centre mapping in departmental interoperability
   ↓
Authorized departmental interoperability reviewer
~~~

# Scalability

Page by the stable responsibility centre mapping identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior responsibility centre mapping readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `source_namespace`, `external_id`, `local_ref`, `valid_interval`, `qualification`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-D, verify the exact responsibility centre mapping evidence and independent status. **Compatibility and cutover (NotRun).** Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation.
