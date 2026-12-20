<!-- Qualify unresolved obligations in partnerships dissolution / closure; planned design only, no implementation claimed. -->

# Ownership

This file owns unresolved obligations administrative evidence status, stable source links and retained decisions in partnerships dissolution / closure.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Return separate pending, disputed, missing evidence and known residual; never drop omitted creditors. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped dissolution / closure source references
   ↓
Qualify unresolved obligations in partnerships dissolution / closure
   ↓
Authorized partnerships dissolution / closure reviewer
~~~

# Scalability

Page by the stable unresolved obligations identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior unresolved obligations readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-10: Dissolve with USD 300 creditor amount and paid omitted, then record verified USD 120 settlement. Expected: Show unknown first, then 180 outstanding; not 0. FS78-12 (NotRun): Create a final distribution plan with an unresolved creditor and an unverified asset sale. Expected: No final distributable figure or closure; preserve provisional explicit scenarios. At Rev176 P05, verify the exact unresolved obligations evidence and independent status. USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction.
