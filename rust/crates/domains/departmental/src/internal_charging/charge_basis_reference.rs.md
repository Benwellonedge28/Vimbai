<!-- Qualify charge basis reference in departmental internal charging; planned design only, no implementation claimed. -->

# Ownership

This file owns charge basis reference administrative evidence status, stable source links and retained decisions in departmental internal charging.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Distinguish approved cost driver and its actual evidence; no implicit equal-share fallback. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped internal charging source references
   ↓
Qualify charge basis reference in departmental internal charging
   ↓
Authorized departmental internal charging reviewer
~~~

# Scalability

Page by the stable charge basis reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior charge basis reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-09: Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. HD84-10 (NotRun): Compare complete verified zero driver input with missing driver source. Expected: First report undefined denominator or explicit authorized fallback; second reports incomplete, not an invented equal split. At Rev176 D136-F, verify the exact charge basis reference evidence and independent status. **Profile independence (NotRun).** Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity.
