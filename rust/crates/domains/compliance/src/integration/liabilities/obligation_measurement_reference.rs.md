<!-- Qualify obligation measurement reference in compliance integration / liabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns obligation measurement reference administrative evidence status, stable source links and retained decisions in compliance integration / liabilities.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Source owners retain mutations and decisions. An acknowledgement, signal, attachment, checksum, formula or amount agreement cannot independently qualify another owner's facts, coverage or effects. Current audience approval gates each read. For obligation measurement reference, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / liabilities source references
   ↓
Qualify obligation measurement reference in compliance integration / liabilities
   ↓
Authorized compliance integration / liabilities reviewer
~~~

# Scalability

Page by the stable obligation measurement reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior obligation measurement reference readback state unchanged. Never infer a pass.

# Serialization

Version `SourceOwner`, `Scope`, `SubjectRef`, `Edition`, `OwnerReceipt`, `EvidenceCoverage`, `PolicyRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 Q, verify the exact obligation measurement reference evidence and independent status. A valid event indicates an Accounting request but no committed receipt. An assessment displays pending evidence, not a posted transaction or passed control.
