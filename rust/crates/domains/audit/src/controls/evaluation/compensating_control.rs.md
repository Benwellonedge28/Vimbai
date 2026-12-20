<!-- Compensating Control; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensating control contract within Audit `controls/evaluation`. Planned target `src/controls/evaluation/compensating_control.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 976. The planned target `src/controls/evaluation/compensating_control.rs` is declared in its pinned owner design, line 976.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Keep the compensating control value attached to the qualified controls / evaluation work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
qualified control requirements and sampled operating records
   ↓
Compensating Control
   ↓
recorded audit assessments
~~~

# Scalability

No semantic limit is imposed on eligible compensating control inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A control design is approved but no execution was observed in three specified periods. Design may be qualified; operating effectiveness remains untested, not Passed. In the compensating control projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
