<!-- Audit compliance legacy assessment identity; planned design only, no implementation claimed. -->

# Ownership

This file owns compatibility adapter administrative evidence status, stable source links and retained decisions in audit compliance / legacy.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Retain original legacy rows and public behavior until qualified consumers have a versioned migration. Archived display defects remain labelled historic; they cannot be advertised as correct new results. Compatibility adapter keeps exact original input and maps only known qualified references; fail cutover on a lossy or ambiguous mapping. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped compliance / legacy source references
   ↓
Audit compliance legacy assessment identity
   ↓
Authorized audit compliance / legacy reviewer
~~~

# Scalability

Page by the stable compatibility adapter identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use Safe Rust and synthetic scoped fixtures. This design qualifies inert readback only and cannot mutate an authoritative source.

# Errors

When qualification fails, return the fixture-specific discrepancy with unchanged prior evidence and no inferred pass.

# Serialization

Version `LegacyId`, `Scope`, `AdapterEdition`, `SourceRevision`, `MappingRef`, `Outcome`, `CompatibilityLabel`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Original Rev176 §V is the governing scenario. New module-specific negative case (proposed): A synthetic legacy row has assessment ref A42 with a blank framework revision; two distinct archived framework editions both contain control C7 and both report a pass. Return AmbiguousMapping and preserve the original blank revision, never assigning the record to the current edition.
