# Ownership

This file owns the planned property family surface in rust/crates/application/automation-hands, specifically rental invoice draft, lease-review/inspection/valuation preparation and property-record reconciliation bindings. Exact master: rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md:1294, pinned reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 plus the composed design preview through Batch143. It owns only the declaration boundary and child interface visibility, without creating new business logic or authority.

Exact direct child companion declarations (5):
- `rust/crates/application/automation-hands/src/actions/property/prepare_rental_invoice.rs.md` — master line 1295; exact planned child prepare_rental_invoice.rs.
- `rust/crates/application/automation-hands/src/actions/property/prepare_lease_review.rs.md` — master line 1296; exact planned child prepare_lease_review.rs.
- `rust/crates/application/automation-hands/src/actions/property/prepare_property_inspection.rs.md` — master line 1297; exact planned child prepare_property_inspection.rs.
- `rust/crates/application/automation-hands/src/actions/property/prepare_property_valuation.rs.md` — master line 1298; exact planned child prepare_property_valuation.rs.
- `rust/crates/application/automation-hands/src/actions/property/reconcile_property_records.rs.md` — master line 1299; exact planned child reconcile_property_records.rs.

# Does not own

It does not own the implementation of any child, actual execution, private or live data retrieval, access/approval decisions, financial commitments or governing policy. It consumes external owner outcome references and preserves their qualification. Importing or declaring this family must not create any side effect.

# Invariants

Review proposal not real inspection, title transfer, valuation approval or recognized revenue; retain exact Property/Lease owner identity.

Every declared child listed in the exact master family has one and only one owning companion, no silent alias modules, and version-independent family documentation must not be confused with runtime support. Unknown or missing child qualification is unresolved, not success.

# Integration

```text
caller-supplied reference descriptor and typed owner outcome metadata
    ↓
src/actions/property/mod.rs
    ↓
named owner-local child interface and dependent contract reader
```

The family exposes exactly the master-defined children above; their own contracts determine logical fields and outcome classifications. Domain/Runtime/Security/Ledger owners remain independently authoritative.

# Scalability

No semantic limit is imposed on the number of requests or referenced work items handled by the declared interfaces. The facade does not impose cardinality or resource policy; use caller budget and explicit incomplete outcome from the named child without silently omitting members.

# Determinism

Identical descriptor identity, exact child version and caller-supplied context yield stable interface selection. No global mutable registry lookup, ambient time, arbitrary name-based routing or heuristic fallback is introduced by the facade. Unordered interface identities are canonical and missing qualification remains explicit.

# Resource safety

The planned family uses Safe Rust, preserving typed ownership and scoped references. Module declaration must not spawn work, allocate processing resources, write records, make network operations, contact people or initiate financial effects. Child resource budgets and cancellation remain owner-controlled; no fabricated result after interruption.

# Errors

Report missing or unsupported named child interface, incompatible contract version, unresolved contextual evidence and incomplete qualification distinctly. Do not swallow child errors or promote a binding/descriptor status to success, authority or commitment.

# Serialization

Any family-level interface inventory carries stable canonical child name, contract version and exact owning reference, preserving scope/qualification separately. The module declarations define no new financial record or wire protocol; delegate typed values to canonical owners and reject unknown mandatory semantics.

# Testing

Proposed synthetic acceptance: Toy properties P1/P2 same title, different IDs; P1 draft invoice and assessment do not qualify P2.

Assert exact direct-child closure (5 declarations), including the canonical source-to-companion alias where present, with no duplicate or missing names. Confirm family import has no side effects and child evidence status remains independent. Acceptance: NotRun.
