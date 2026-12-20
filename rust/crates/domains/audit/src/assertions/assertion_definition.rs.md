<!-- Qualify assertion definition in audit assertions; planned design only, no implementation claimed. -->

# Ownership

This file owns assertion definition evidence, qualification and historical references in assertions.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Keep the assertion definition value attached to the qualified assertions work record; presence alone does not cover another scope, assertion, period or status. Keep this assertions outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified assertions input for assertion definition
   ↓
Qualify assertion definition in audit assertions
   ↓
Authorized audit assertions reviewer
~~~

# Scalability

Page assertion definition by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact assertion definition evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior assertion definition unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 D against the named assertion definition evidence kind: Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun.
