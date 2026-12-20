<!-- Qualify remediation assignment in compliance remediation / lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns remediation assignment administrative evidence status, stable source links and retained decisions in compliance remediation / lifecycle.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. An allegation, recommendation, assigned correction, control implementation and independent verification are different. No autonomous punitive action, contact or change in user's financial/legal/employee status. Report protected case metadata only within scope. Record original case and qualified reviewer for remediation assignment; pending, proposed and independently resolved remain distinct without automatic punitive or external effect. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped remediation / lifecycle source references
   ↓
Qualify remediation assignment in compliance remediation / lifecycle
   ↓
Authorized compliance remediation / lifecycle reviewer
~~~

# Scalability

Page by the stable remediation assignment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior remediation assignment readback state unchanged. Never infer a pass.

# Serialization

Version `CaseId`, `FindingRef`, `Scope`, `OwnerRef`, `ActionRevision`, `RetestRef`, `ReviewEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 M, verify the exact remediation assignment evidence and independent status. Management records a correction as done, but independent retest still fails. Keep the issue open; no automatic punitive decision or false closure.
