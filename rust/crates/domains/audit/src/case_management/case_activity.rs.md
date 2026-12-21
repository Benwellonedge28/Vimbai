# Ownership

This file owns the case activity contract within Audit `case_management`. Planned target `src/case_management/case_activity.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2902.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:2902](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2902).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep allegations, hypotheses, confirmations and supported findings separate. Only consensual or already authorized evidence collection is in scope. Technology Audit accepts defensive review evidence; no intrusion, external probes or exploit procedure. Keep the case activity value attached to the qualified investigations work record; presence alone does not cover another scope, assertion, period or status.

**File-specific invariant:** Administrative case activity notes retain original source IDs and review editions, distinct from evidence content or an investigative action.

# Integration

```text
approved case scope and qualified audit evidence
   ↓
case activity
   ↓
inert independent case workpapers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible case activity inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `AuthorityMissing`, `ConfirmationUnverified`, `InsufficientEvidence`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `CaseId`, `Scope`, `Purpose`, `SourceRef`, `AuthorityRef`, `ConfirmationEvidence`, `ConclusionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [T](../../AUDIT-ACCEPTANCE-150.md#t) and check the case activity invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Case C contains reviewed note A1 and a proposed note A2. Replay A1 produces no new activity; A2 remains proposed and no contact follows.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#t`. This is design qualification only; execution and owner acceptance remain NotRun.
