<!-- Qualify duplicate operation detection in partnerships recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns duplicate operation detection administrative evidence status, stable source links and retained decisions in partnerships recovery.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. For duplicate operation detection, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recovery source references
   ↓
Qualify duplicate operation detection in partnerships recovery
   ↓
Authorized partnerships recovery reviewer
~~~

# Scalability

Page by the stable duplicate operation detection identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior duplicate operation detection readback state unchanged. Never infer a pass.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P08, verify the exact duplicate operation detection evidence and independent status. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals.
