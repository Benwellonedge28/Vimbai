<!-- Qualify contact authorisation in human resources personnel / emergency contacts; planned design only, no implementation claimed. -->

# Ownership

This file owns contact authorisation administrative evidence status, stable source links and retained decisions in human resources personnel / emergency contacts.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Detached record references and artifacts remain protected. Render minimum data, exclude secrets and sensitive existence signals, respect current qualified approval and retention. A former role or cached decision cannot provide access. For contact authorisation, disclose only authorized fields for declared purpose with current access status; never expose a protected record through diagnostics or cache presence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped personnel / emergency contacts source references
   ↓
Qualify contact authorisation in human resources personnel / emergency contacts
   ↓
Authorized human resources personnel / emergency contacts reviewer
~~~

# Scalability

Page by the stable contact authorisation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contact authorisation readback state unchanged. Never infer a pass.

# Serialization

Version `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `PolicyEdition`, `RetentionStatus`, `DisclosureEvidence`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 N, verify the exact contact authorisation evidence and independent status. Previously authorized reviewer loses access after an export is staged. Retry at delivery is denied and reveals no protected record names, counts or private document links.
