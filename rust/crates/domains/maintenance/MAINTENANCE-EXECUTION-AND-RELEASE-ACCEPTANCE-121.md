# Ownership

This file owns the Rev121 Maintenance execution and release acceptance candidates at pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Maintenance has no runtime crate or Cargo manifest at this pin.

# Does not own

This file does not own equipment operation, actual safety decisions or financial accounting.

# Invariants

Pinned [Workflow orchestrator](../workflow/src/orchestration.rs) records completed steps without invoking their named services. Thus a completed orchestration is not Maintenance execution, a provider receipt, testing evidence or a qualified return-to-service decision.

# Integration

```text
scoped Maintenance evidence fixtures and independent fake owners
   ↓
Maintenance execution and release conformance
   ↓
Maintenance implementers and acceptance reviewers
```

# Scalability

No semantic limit is imposed on eligible cases. Test durable interruption under explicitly admitted capacity and exact continuation.

# Determinism

Fix source edition, qualified time, object scope and interruption points. Validate state by independently confirmed outcome.

# Resource safety

Do not operate equipment, create financial effects or use real safety authority in these fixtures.

# Errors

Pass, blocked, unknown, failed and NotRun are separate. Adjacent test suites do not exercise the unimplemented feature.

# Serialization

Store fixture version, repository pin, backend and typed disposition outside the design archive.

# Testing

## Handoff qualification

E02: inspection and evidence of completion do not substitute for a current configuration-specific release decision.

Pinned owner: `rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## E01

**NotRun.** Mark Workflow complete without running a named service. Maintenance remains unresolved. Simulate loss of reply after a permitted local work record commits; query the original scoped operation and verify one actual record.

## E02

**NotRun.** Record finished work, a successful inspection and a revoked release decision. Display technical completion, keep return-to-service blocked and require a current competent decision for the exact configuration.

## E03

**NotRun.** Attach a qualified certificate to instrument A while its earlier observed reading came from instrument B. Keep the test status unresolved until correct evidence exists; preserve as-found and as-left separately.

## E04

**NotRun.** Contractor claims 10 completed items, independent review accepts 7. Keep scope and pending balance separate; an invoice reference alone does not imply three additional acceptances or settlement.

## E05

**NotRun.** Issue 7, verify consumption of 5 and independently confirm return of 1 in the same unit. Leave 1 unresolved; do not infer write-off, settlement or asset posting. Replayed movement receipt cannot increase consumption.

## E06

**NotRun.** Record removal, accepted replacement and competent technical completion. Keep release pending when asset owner or safety outcome is missing. A technical withdrawal is not financial disposal.

## E07

**NotRun.** Record completion against a superseded procedure version. Maintain historical activity but do not qualify current acceptance using only that completion claim.

## E08

**NotRun.** A new failure report has the same title and component count as an older one but references a different scoped serial. Preserve distinct facts and require verification before linking causes or release.
