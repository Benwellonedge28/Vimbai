<!-- Qualify transaction count in departmental allocation drivers / transactions; planned design only, no implementation claimed. -->

# Ownership

This file owns transaction count administrative evidence status, stable source links and retained decisions in departmental allocation drivers / transactions.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Count unique qualified transactions with stable identity once; no duplicate retry effects. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped allocation drivers / transactions source references
   ↓
Qualify transaction count in departmental allocation drivers / transactions
   ↓
Authorized departmental allocation drivers / transactions reviewer
~~~

# Scalability

Page by the stable transaction count identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior transaction count readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-09: Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. HD84-10 (NotRun): Compare complete verified zero driver input with missing driver source. Expected: First report undefined denominator or explicit authorized fallback; second reports incomplete, not an invented equal split. At Rev176 D136-F, verify the exact transaction count evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
