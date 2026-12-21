# Ownership

This file owns the planned API Server services reconciliation read-side projection contract at `rust/apps/api-server/src/endpoints/services/reconciliation.rs`, identified in the [pinned owner design](../../../API-SERVER-DESIGN.md) at line 2203. It is a documentation-only boundary; implementation is not present.

# Does not own

This file does not own domain rules, financial recognition, ledger posting, Book membership, governance authority, access decisions, credentials, external operations or the owner's persistent records. It does not create or mutate authoritative state.

# Invariants

Service-order, completion and external evidence identities stay separate; completion label does not prove settlement. Any missing required owner evidence or permitted scope produces an explicit unqualified result, not inferred authority.

# Integration

```text
synthetic owner-provided services record or contract catalogue
   ↓
reconciliation read-side projection or module declaration
   ↓
typed authorized response metadata
```

Only approved field projections are in scope. No live route invocation, external communication, or operational effect is specified.

# Scalability

No semantic limit is imposed on eligible services reconciliation records. Operational budgets and scoped continuation may bound a response; disclose incomplete results without treating omitted records as absent.

# Determinism

Use the exact owner-provided identity, evidence edition, snapshot scope and status. Identical authorized inputs and schema editions yield identical projections or catalogue results independent of wall clock and presentation order.

# Resource safety

Use safe Rust and checked exact values via Common where numeric fields occur. Apply configured resource budgets, cancellation and minimal permitted projections. Exclude private incidental fields and any credential material from diagnostics.

# Errors

Distinguish unsupported contract, owner evidence unavailable, scope unqualified, invalid record and incomplete projection; do not treat unknown as verified zero or report an unsupported outcome as successful.

# Serialization

Version the logical contract and carry opaque scoped owner reference, source edition, explicit completeness and outcome status. Preserve exact units/currency if present. Absent, invalid and confirmed zero are distinct. No credentials or live addresses appear in the record fixture.

# Testing

[API129-SERVICES-RECONCILIATION] proposed offline fixture: Two equal amounts with unrelated service-completion IDs remain separate. Compare exact scope, identity, status and edition; confirm no state mutation. The case remains **NotRun**. Owner-wide acceptance reference: [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08).
