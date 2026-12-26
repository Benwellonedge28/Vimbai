# Ownership

This file owns the design of reconciliation evidence outcome status at the exact planned owner-local path `src/lifecycle/reconciliation/reconciliation_result.rs`. Documentary source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1470. This is an abstract record-reference/evidence interface specification; it does not implement operations.

# Does not own

The actual authoritative component owns decisions and effects. This document does not own authentication mechanisms, credential handling, authorization, protected information, legal decisions, financial transactions, data movement or executable workflows. No permissions or governing authority follow from a metadata reference.

# Invariants

- An incomplete or unknown reconciliation observation is not successful history preservation or a completed owner decision.
- The cited owner and document edition remain attributable.
- Documentary readiness and operationally verified behavior remain distinct.

# Integration

```text
synthetic owner-attributed reconciliation evidence outcome status description
    ↓
reconciliation_result abstract reference contract
    ↓
design verification reviewer
```

This is an interface boundary design, not an operational procedure.

# Scalability

No semantic limit is imposed on reconciliation result descriptions. Resource limits and execution belong to the owning implementation, not these documentary labels.

# Determinism

Equivalent synthetic descriptions retain the same meaning for an identical scope, edition and attribution. Different labels, absent evidence and unverified states remain observable and must not be collapsed into success.

# Resource safety

Use invented, inert labels only, with no credentials, personal records, live endpoints or protected resources. This specification neither stores nor mutates real data.

# Errors

Missing reference attribution, unmatched editions or absent result evidence remain distinct unresolved, Blocked, Failed or NotRun documentary states. They cannot establish actual authorization, commitment or completion.

# Serialization

Proposed descriptive metadata: reconciliation ref, compared edition refs, reported status. These describe abstract interface evidence, not wire or storage mechanisms, secrets or production records.

# Testing

Proposed synthetic case `ID140-7897` — NotRun: Mock reconciliation X1 names both record editions but outcome NotRun; X2 has Failed. Neither can be called reconciled on reference presence alone. The case qualifies this documentary interface distinction only; no actual identity behavior is verified.

## Candidate 146: pending documentary reference clarification

This appendix proposes narrow reference-description extensions for owner adoption. Existing contracts and limits of authority remain authoritative; no implementation, active policy, authorization, actual data processing, or live operation is introduced. All examples are invented metadata. Preserve predecessor bytes and existing test statuses. Reference-field names are illustrative only; no wire schema or storage mechanism is defined.

**Legacy capability:** `rust/crates/domains/identity/src/recovery/recovery_plan.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4682`).

Allow an owner-attributed reconciliation-plan reference, original operation reference, expected evidence description, predecessor edition and proposed unresolved-result classification to accompany reconciliation result metadata. These fields describe a proposed review record only; Runtime/Database own actual recovery orchestration and Security retains authority over actual protected action.

Fixture A146-R11: plan reference K11 cites predecessor edition 2 while observed record is edition 3 and result evidence absent. Expected: metadata marked stale or unresolved; no replay, plan execution or verified completion claimed. **NotRun**; documentary oracle, not runtime evidence.

**Legacy capability:** `rust/crates/domains/identity/src/recovery/recovery_verification.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4684`).

Distinguish reconciliation-result reference from an independently owner-reported outcome verification reference. Require matching original operation, scope, compared editions and referenced owner outcome for documentary qualification; mismatched references remain visible and unresolved rather than converting ordinary verification receipt into completed recovery.

Fixture A146-R12: receipt for operation O12 names revision 2, while external result reference names O13 revision 3. Expected: no documentary qualification of recovery; both observations retained distinctly. **NotRun**; documentary oracle, not runtime evidence.
