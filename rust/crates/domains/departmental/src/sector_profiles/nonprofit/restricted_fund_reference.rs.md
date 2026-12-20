<!-- Qualify restricted fund reference in departmental sector profiles / nonprofit; planned design only, no implementation claimed. -->

# Ownership

This file owns restricted fund reference administrative evidence status, stable source links and retained decisions in departmental sector profiles / nonprofit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Retain owner-defined restrictions and reporting dimensions across reorganizations. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped sector profiles / nonprofit source references
   ↓
Qualify restricted fund reference in departmental sector profiles / nonprofit
   ↓
Authorized departmental sector profiles / nonprofit reviewer
~~~

# Scalability

Page by the stable restricted fund reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior restricted fund reference readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `profile_ref`, `programme_ref`, `restriction_ref`, `edition`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-F, verify the exact restricted fund reference evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
