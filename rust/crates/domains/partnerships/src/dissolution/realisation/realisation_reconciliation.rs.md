<!-- Qualify realisation reconciliation in partnerships dissolution / realisation; planned design only, no implementation claimed. -->

# Ownership

This file owns realisation reconciliation administrative evidence status, stable source links and retained decisions in partnerships dissolution / realisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Reconcile each asset, ownership transfer, proceeds and ledger linkage under same qualified cut. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped dissolution / realisation source references
   ↓
Qualify realisation reconciliation in partnerships dissolution / realisation
   ↓
Authorized partnerships dissolution / realisation reviewer
~~~

# Scalability

Page by the stable realisation reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior realisation reconciliation readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-12: Create a final distribution plan with an unresolved creditor and an unverified asset sale. Expected: No final distributable figure or closure; preserve provisional explicit scenarios. FS78-16 (NotRun): Prepare a report when one Accounting receipt is missing and one ledger value is proven zero. Expected: Report partial coverage and distinguish missing from measured zero; no release of protected identities. At Rev176 P08, verify the exact realisation reconciliation evidence and independent status. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals.
