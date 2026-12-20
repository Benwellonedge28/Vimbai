<!-- Qualify renewal requirement in human resources international employment / work authorisation; planned design only, no implementation claimed. -->

# Ownership

This file owns renewal requirement administrative evidence status, stable source links and retained decisions in human resources international employment / work authorisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Preserve the applicable effective interval and owner edition for renewal requirement; new review must not rewrite earlier employment, eligibility or payroll history. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped international employment / work authorisation source references
   ↓
Qualify renewal requirement in human resources international employment / work authorisation
   ↓
Authorized human resources international employment / work authorisation reviewer
~~~

# Scalability

Page by the stable renewal requirement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior renewal requirement readback state unchanged. Never infer a pass.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 C, verify the exact renewal requirement evidence and independent status. A fixed-term contract extension is offered but not accepted. The previous effective end remains operative, and a pending offer cannot qualify worked time under the later period.
