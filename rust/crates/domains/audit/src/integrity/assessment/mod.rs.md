# Ownership

This file owns the integrity / assessment module surface contract within Audit `integrity/assessment`. Planned target `src/integrity/assessment/mod.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1595.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Use established verified providers only. Keep check results for bytes, current authority, history coverage and original source evidence independent. Unavailable checkpoints yield NotVerified, not a claim about protections or underlying algorithms. Expose only the mapped child interfaces from this root: `duplicate_event.rs`, `incomplete_history.rs`, `integrity_assessment.rs`, `invalid_signature.rs`, `missing_event.rs`, `modified_event.rs`, `sequence_conflict.rs`, `sequence_gap.rs`, `untrusted_checkpoint.rs`. Importing them does not create an engagement or grant authority.

# Integration

```text
canonical audited evidence and approved verification providers
   ↓
integrity / assessment module surface
   ↓
independent verification report
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible integrity / assessment module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ProviderUnavailable`, `MissingCheckpoint`, `CoverageGap`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EnvelopeEdition`, `Scope`, `SubjectRef`, `Revision`, `CoverageRange`, `CheckpointRef`, `VerifierOutcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [J](../../../AUDIT-ACCEPTANCE-150.md#j) and check the integrity / assessment module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L1595) declares this planned path. Nothing here asserts implemented behavior. Extend [J](../../../AUDIT-ACCEPTANCE-150.md#j) using only scoped synthetic fixtures:

One absent result is MissingProcedure and another failed observation remains Failed. Composition never treats either as Passed and import makes zero owner calls.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
