# Ownership

This file owns the opinions / issuance module surface contract within Audit `opinions/issuance`. Planned target `src/opinions/issuance/mod.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 2643.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Pin the evidence and review revision. Draft, review, approval, issue and amendment are distinct; an opinion does not itself post, certify untested systems or suppress an unresolved limitation. Expose only the mapped child interfaces from this root: `opinion_amendment.rs`, `opinion_authorisation.rs`, `opinion_issuance.rs`, `opinion_review.rs`, `opinion_signature_reference.rs`. Importing them does not create an engagement or grant authority.

# Integration

```text
reviewed evidence and approved methodologies
   ↓
opinions / issuance module surface
   ↓
authorized opinion issuer
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible opinions / issuance module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReviewMissing`, `ConclusionBlocked`, `ApprovalStale`, `LimitationUnresolved`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ConclusionId`, `EngagementRevision`, `LimitationRef`, `ReviewerId`, `ApprovalRef`, `Edition`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [M](../../../AUDIT-ACCEPTANCE-150.md#m) and check the opinions / issuance module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2643) declares this planned path. Nothing here asserts implemented behavior. Extend [M](../../../AUDIT-ACCEPTANCE-150.md#m) using only scoped synthetic fixtures:

R2 materially changes the evidence on R1. Preserve the approved R1 but refuse its approval for R2 and issue no document through the facade.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
