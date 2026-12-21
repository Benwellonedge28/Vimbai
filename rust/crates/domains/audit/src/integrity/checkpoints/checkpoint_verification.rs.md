# Ownership

This file owns the checkpoint verification contract within Audit `integrity/checkpoints`. Planned target `src/integrity/checkpoints/checkpoint_verification.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1592.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Use established verified providers only. Keep check results for bytes, current authority, history coverage and original source evidence independent. Unavailable checkpoints yield NotVerified, not a claim about protections or underlying algorithms. Bind checkpoint verification to scope, immutable evidence edition and its recorded predecessor or cutoff. Results from another edition do not qualify this read.

# Integration

```text
canonical audited evidence and approved verification providers
   ↓
checkpoint verification
   ↓
independent verification report
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible checkpoint verification inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ProviderUnavailable`, `MissingCheckpoint`, `CoverageGap`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EnvelopeEdition`, `Scope`, `SubjectRef`, `Revision`, `CoverageRange`, `CheckpointRef`, `VerifierOutcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [J](../../../AUDIT-ACCEPTANCE-150.md#j) and check the checkpoint verification invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L1592) declares this planned path. Nothing here asserts implemented behavior. Extend [J](../../../AUDIT-ACCEPTANCE-150.md#j) using only scoped synthetic fixtures:

Checkpoint requests twelve exact scoped references; eleven independently valid leaves coverage Incomplete(11/12), and another scope's checkpoint cannot fill the gap.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
