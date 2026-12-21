# Ownership

This file owns the design contract for reconstruction contract for read projections from recorded history. The planned source placement is `rust/crates/domains/manufacturing/src/projections/rebuild.rs`, listed in `rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md` at line 2201 (63\. Operational projections). This companion specifies administrative manufacturing record semantics only, not physical procedures, live industrial control or safety-critical operation.

# Does not own

This file does not own machinery controls, industrial safety decisions, production recipes, external hardware connectivity, Security release permissions, Inventory stock movement, Costing allocation, Accounting recognition, Ledger Core financial commitment, or Ledger Services receipts. It does not duplicate Runtime, Database, or Platform Events.

# Invariants

- Distinct manufacturing record references retain their source namespace, recorded revision, original operation identity and explicit unresolved status; a reference is not equivalent to confirmation.
- For this contract: Projection rebuilt from same immutable record revisions. Rebuilt documentary state matches previous projection; source remains unmodified.
- Recording an observation cannot establish physical execution, quality release, stock acceptance, cost allocation or a posted financial effect.

# Integration

```text
manufacturing administrative records and qualified owner receipt references
    ↓
projections/rebuild
    ↓
manufacturing documentary projection or reconciliation consumer
```

Only existing approved owner contracts may provide the documentary reference. The consumer must not reinterpret a reported observation as a confirmed production effect, permission or authoritative receipt.

# Scalability

No semantic limit is imposed on the number of independent documentary references for reconstruction contract for read projections from recorded history. Resource capacity is handled by existing owner-managed storage and explicit resource budgets; resource exhaustion does not justify discarding historical entries.

# Determinism

For an identical set of source record references, recorded revisions and explicit unresolved markers, the documentary interpretation does not depend on incidental display labels or arrival order. For incomplete or conflicting source sets preserve the documentary limitation; never substitute a newer revision or fabricate a complete projection.

# Resource safety

Use bounded record pages and explicit work budgets. Retain an incomplete status when a budget is exhausted rather than dropping unresolved records. The design requires no live machinery controls, physical procedures, confidential formulation contents, credentials or external access. No protected source content belongs in diagnostics.

# Errors

A missing reference remains unresolved, a contradictory source annotation remains disputed, and an unsupported source format remains unqualified. These conditions are distinct from an established source fact; no inferred production confirmation, quality release, inventory effect or financial result is permitted.

# Serialization

Preserve the reference type, source namespace, original operation identity and revision, receipt kind, declared units or source quantities when supplied, recorded/effective dates, and unknown/disputed annotations. Reuse Common typed quantities and approved storage contracts, not a newly invented wire schema. No recipe, sensitive equipment data, or unqualified receipt may be serialized.

# Testing

Proposed MF138-8625 (NotRun). Fixture: Projection rebuilt from same immutable record revisions. Expected: Rebuilt documentary state matches previous projection; source remains unmodified. Check the distinct documentary reference identities and their recorded revisions, not only counts or display strings. No runtime implementation, industrial procedure or protected-operation approval is implied by this fixture.
