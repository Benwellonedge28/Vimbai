<!-- Qualify valuation and allocation in audit assertions / balances; planned design only, no implementation claimed. -->

# Ownership

This file owns valuation and allocation administrative evidence status, stable source links and retained decisions in audit assertions / balances.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Keep the valuation and allocation value attached to the qualified assertions / balances work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped assertions / balances source references
   ↓
Qualify valuation and allocation in audit assertions / balances
   ↓
Authorized audit assertions / balances reviewer
~~~

# Scalability

Page by the stable valuation and allocation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior valuation and allocation readback state unchanged. Never infer a pass.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 D, verify the exact valuation and allocation evidence and independent status. Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun.
