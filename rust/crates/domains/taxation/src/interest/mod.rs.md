# Ownership

This file owns the planned Taxation interest module surface at [pinned master line 2067](../../TAXATION-DESIGN.md). It exposes only eight owner-local interfaces listed below. This document specifies the facade only; implementation is not present.

# Does not own

This file does not own statutory interpretation, rate selection, assessment, tax calculations, accounting recognition, authorization, actual settlement or Ledger posting. No business operation starts on import. Penalties is an independent sibling module.

# Invariants

The exact planned direct-child surface consists of [tax interest definition](tax_interest_definition.rs.md), [interest rate binding](interest_rate_binding.rs.md), [interest period](interest_period.rs.md), [late payment interest](late_payment_interest.rs.md), [refund interest](refund_interest.rs.md), [compound interest binding](compound_interest_binding.rs.md), [interest assessment](interest_assessment.rs.md), and [interest reconciliation](interest_reconciliation.rs.md). Each child retains its own typed contract; importing this facade does not create an assessment, qualification, amount, approval or settlement. Missing authority, source edition, or legal policy remains unresolved. Nothing may assume a universal default rate or legal treatment.

# Integration

```text
independently qualified administrative references
   ↓
interest module surface
   ↓
owner-local interest contract descriptors
```

Readback and composition are distinct from downstream policy or posting. This facade does not re-export the penalties sibling as a child.

# Scalability

No semantic limit is imposed on eligible interest descriptors. Use configured operational budgets. A paged inventory identifies its source edition and incompleteness without truncation masquerading as completion.

# Determinism

The eight direct interface identities resolve under one pinned owner edition; repeated reads of that edition produce the same interface set, independent of directory enumeration order. Distinguish absence from zero and unknown from a qualified reviewed value.

# Resource safety

Safe Rust only. No externally induced effects from module import. Release temporary readback resources without losing the identity of any independently retained source evidence.

# Errors

Missing, conflicting or wrong-owner interface references block facade qualification; they do not change any amount, assessment, application, policy or report.

# Serialization

If represented as a portable inventory, version the owner path, source edition and exact child references. Do not serialize an executable handler, implicit legal rule, runtime grant or unverified assessment result.

# Testing

Proposed; **NotRun**. Verify the exact eight direct child names in the pinned tree; a ninth child, missing child or penalties child fails the qualification check without changing any independently recorded assessment. Apply the owner [acceptance case F](../../TAXATION-ACCEPTANCE-162.md#f) as the historical independent application-evidence guard; import and cataloguing alone do not establish application.
