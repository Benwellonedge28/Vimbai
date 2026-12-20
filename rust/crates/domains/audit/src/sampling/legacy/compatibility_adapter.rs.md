<!-- Audit legacy sample population mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns compatibility adapter administrative evidence status, stable source links and retained decisions in audit sampling / legacy.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Retain original legacy rows and public behavior until qualified consumers have a versioned migration. Archived display defects remain labelled historic; they cannot be advertised as correct new results. Compatibility adapter keeps exact original input and maps only known qualified references; fail cutover on a lossy or ambiguous mapping. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped sampling / legacy source references
   ↓
Audit legacy sample population mapping
   ↓
Authorized audit sampling / legacy reviewer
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

**Proposed; NotRun.** Original Rev176 §V is the governing scenario. New module-specific negative case (proposed): Two synthetic archived sample populations each have item 008. A legacy sample row lacks the population reference but reports a reviewed item. Retain the original row and mark the migration mapping ambiguous; do not count either population item as sampled or reviewed.
