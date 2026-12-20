<!-- Qualify settlement evidence in partnerships settlements / reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns settlement evidence administrative evidence status, stable source links and retained decisions in partnerships settlements / reconciliation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Preserve minimized native receipts and evidence links with authority revision without exporting credential material. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped settlements / reconciliation source references
   ↓
Qualify settlement evidence in partnerships settlements / reconciliation
   ↓
Authorized partnerships settlements / reconciliation reviewer
~~~

# Scalability

Page by the stable settlement evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior settlement evidence readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-10: Dissolve with USD 300 creditor amount and paid omitted, then record verified USD 120 settlement. Expected: Show unknown first, then 180 outstanding; not 0. FS78-11 (NotRun): Double-submit same USD 120 settlement under an equivalent original operation or different claim. Expected: Replay once for identical operation; reject economic evidence reuse across claims. At Rev176 P08, verify the exact settlement evidence evidence and independent status. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals.
