# Ownership

This file owns the proposed `collateral::reconciliation` Contracts boundary. Implement it at `src/collateral/reconciliation.rs` after the corresponding qualified gates are available.

Exact planned location: [pinned master](../../CONTRACTS-DESIGN.md) line 1374; design only, not implementation or execution evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Check source asset IDs, coverage, priority and effective intervals rather than merely equal totals. Verify exact scope; agreement does not imply custody, enforcement, collection or release.

Reconciliation rule: Reconciliation receipt must identify exact asset and coverage interval; equal reported totals on different identifiers remain discrepant.

# Integration

```text
competent instrument and asset evidence owners
   ↓
collateral::reconciliation
   ↓
Contracts encumbrance and exposure views
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish CoverageUnknown / EvidenceMismatch. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `instrument_id, edition, covered_ref, currency, owner_disposition`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic reports total 50 units but reference asset A and B respectively; display mismatch rather than reconciled.

See [L01](../../CONTRACTS-DELIVERY-AND-TRANSITIONS-ACCEPTANCE-118.md#l01). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
