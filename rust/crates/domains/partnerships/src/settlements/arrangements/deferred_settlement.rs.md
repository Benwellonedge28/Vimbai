<!-- Qualify deferred settlement in partnerships settlements / arrangements; planned design only, no implementation claimed. -->

# Ownership

This file owns deferred settlement administrative evidence status, stable source links and retained decisions in partnerships settlements / arrangements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate deferred due from released obligation and track exact remaining balance. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped settlements / arrangements source references
   ↓
Qualify deferred settlement in partnerships settlements / arrangements
   ↓
Authorized partnerships settlements / arrangements reviewer
~~~

# Scalability

Page by the stable deferred settlement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior deferred settlement readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-10: Dissolve with USD 300 creditor amount and paid omitted, then record verified USD 120 settlement. Expected: Show unknown first, then 180 outstanding; not 0. At Rev176 P05, verify the exact deferred settlement evidence and independent status. USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction.
