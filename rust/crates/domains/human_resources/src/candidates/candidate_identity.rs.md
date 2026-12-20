<!-- Qualify candidate identity in human resources candidates; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate identity administrative evidence status, stable source links and retained decisions in human resources candidates.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind stable scoped applicant identity, prevent accidental cross-employer joins and allow correction history. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped candidates source references
   ↓
Qualify candidate identity in human resources candidates
   ↓
Authorized human resources candidates reviewer
~~~

# Scalability

Page by the stable candidate identity identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior candidate identity readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-02: Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. HD84-12 (NotRun): Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. At Rev176 A, verify the exact candidate identity evidence and independent status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
