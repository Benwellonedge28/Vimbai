<!-- Qualify progression review in human resources apprenticeships; planned design only, no implementation claimed. -->

# Ownership

This file owns progression review administrative evidence status, stable source links and retained decisions in human resources apprenticeships.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Qualify progression review using independently authorized reviewer, scope, reason and expected revision. Any pending or unsupported decision remains inert. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped apprenticeships source references
   ↓
Qualify progression review in human resources apprenticeships
   ↓
Authorized human resources apprenticeships reviewer
~~~

# Scalability

Page by the stable progression review identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior progression review readback state unchanged. Never infer a pass.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 C, verify the exact progression review evidence and independent status. A fixed-term contract extension is offered but not accepted. The previous effective end remains operative, and a pending offer cannot qualify worked time under the later period.
