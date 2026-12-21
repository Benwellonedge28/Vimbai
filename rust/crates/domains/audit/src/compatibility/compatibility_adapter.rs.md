<!-- Compatibility Adapter scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility adapter contract within Audit `compatibility`. Planned target `src/compatibility/compatibility_adapter.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 3907. The pinned owner design declares `src/compatibility/compatibility_adapter.rs` at line 3907.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Retain original legacy rows and public behavior until qualified consumers have a versioned migration. Archived display defects remain labelled historic; they cannot be advertised as correct new results. Compatibility adapter keeps exact original input and maps only known qualified references; fail cutover on a lossy or ambiguous mapping.

# Integration

~~~text
existing interfaces and preserved snapshots
   ↓
Compatibility Adapter scoped contract
   ↓
compatibility and cutover owners
~~~

# Scalability

No semantic limit is imposed on eligible compatibility adapter inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `LegacyId`, `Scope`, `AdapterEdition`, `SourceRevision`, `MappingRef`, `Outcome`, `CompatibilityLabel`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A stored historic string says 9500% while the original confidence input was 95%. Demonstrate legacy replay unchanged and separately produce 95% from qualified input in the new route. Unknown inputs never receive guessed confidence. File-specific observation to verify: Compatibility adapter keeps exact original input and maps only known qualified references; fail cutover on a lossy or ambiguous mapping. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
