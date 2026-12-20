<!-- Qualify analytical procedure in audit procedures / methods; planned design only, no implementation claimed. -->

# Ownership

This file owns analytical procedure administrative evidence status, stable source links and retained decisions in audit procedures / methods.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Keep the analytical procedure value attached to the qualified procedures / methods work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped procedures / methods source references
   ↓
Qualify analytical procedure in audit procedures / methods
   ↓
Authorized audit procedures / methods reviewer
~~~

# Scalability

Page by the stable analytical procedure identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior analytical procedure readback state unchanged. Never infer a pass.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 D, verify the exact analytical procedure evidence and independent status. Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun.
