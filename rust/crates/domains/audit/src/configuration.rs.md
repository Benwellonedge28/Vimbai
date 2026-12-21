# Ownership

This file owns the configuration contract within Audit `src`. Planned target `src/configuration.rs` appears in the [pinned master](../AUDIT-DESIGN.md) at source line 310.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Configuration preserves approved method edition and unit or currency; unknown inputs, measured zero and uncertainty limits have separate meanings.

Configuration revisions preserve the exact engagement methods and reporting basis used for historical work.

# Integration

```text
approved engagement mandate and scoped references
   ↓
configuration
   ↓
approved engagement work programme
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible configuration inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Engagement E1 pins edition C1; publishing C2 changes no E1 review result and E2 may explicitly select C2.

Apply [A](../AUDIT-ACCEPTANCE-150.md#a) and check the configuration invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
