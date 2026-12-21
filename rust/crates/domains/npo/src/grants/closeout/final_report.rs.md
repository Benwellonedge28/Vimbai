<!-- Qualify final report in npo grants / closeout; planned design only, no implementation claimed. -->

# Ownership

This file owns final report administrative evidence status, stable source links and retained decisions in npo grants / closeout.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind immutable report edition and source cut, with explicit gaps and permitted reviewer audience. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / closeout source references
   ↓
Qualify final report in npo grants / closeout
   ↓
Authorized npo grants / closeout reviewer
~~~

# Scalability

Page by the stable final report identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior final report readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-16: Prepare a report when one Accounting receipt is missing and one ledger value is proven zero. Expected: Report partial coverage and distinguish missing from measured zero; no release of protected identities. At Rev176 N05, verify the exact final report evidence and independent status. With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance.
