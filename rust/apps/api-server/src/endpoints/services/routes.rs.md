# Ownership

This file owns the planned API Server services routes declarative catalogue contract at `rust/apps/api-server/src/endpoints/services/routes.rs`, identified in the [pinned owner design](../../../API-SERVER-DESIGN.md) at line 2198. It is a documentation-only boundary; implementation is not present.

# Does not own

This file does not own domain rules, financial recognition, ledger posting, Book membership, governance authority, access decisions, credentials, external operations or the owner's persistent records. It does not create or mutate authoritative state.

# Invariants

The inert services endpoint catalogue declares only named planned child contracts: service_orders, service_delivery, service_completion, recurring_services, reconciliation. Catalogue presence does not imply availability or authorize a request. Any missing required owner evidence or permitted scope produces an explicit unqualified result, not inferred authority.

Direct required companion designs:
- [service_orders.rs.md](service_orders.rs.md)
- [service_delivery.rs.md](service_delivery.rs.md)
- [service_completion.rs.md](service_completion.rs.md)
- [recurring_services.rs.md](recurring_services.rs.md)
- [reconciliation.rs.md](reconciliation.rs.md)


# Integration

```text
synthetic owner-provided services record or contract catalogue
   ↓
routes read-side projection or module declaration
   ↓
typed authorized response metadata
```

Only approved field projections are in scope. No live route invocation, external communication, or operational effect is specified.

# Scalability

No semantic limit is imposed on eligible services routes records. Operational budgets and scoped continuation may bound a response; disclose incomplete results without treating omitted records as absent.

# Determinism

Use the exact owner-provided identity, evidence edition, snapshot scope and status. Identical authorized inputs and schema editions yield identical projections or catalogue results independent of wall clock and presentation order.

# Resource safety

Use safe Rust and checked exact values via Common where numeric fields occur. Apply configured resource budgets, cancellation and minimal permitted projections. Exclude private incidental fields and any credential material from diagnostics.

# Errors

Distinguish unsupported contract, owner evidence unavailable, scope unqualified, invalid record and incomplete projection; do not treat unknown as verified zero or report an unsupported outcome as successful.

# Serialization

Version the logical contract and carry opaque scoped owner reference, source edition, explicit completeness and outcome status. Preserve exact units/currency if present. Absent, invalid and confirmed zero are distinct. No credentials or live addresses appear in the record fixture.

# Testing

[API129-SERVICES-ROUTES] proposed offline fixture: Compare the exact services catalogue against its 5 declared child contracts; omit one in a synthetic input and require an incomplete catalogue, not an active route. Compare exact scope, identity, status and edition; confirm no state mutation. The case remains **NotRun**. Owner-wide acceptance reference: [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08).
