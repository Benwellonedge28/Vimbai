# Ownership

This file owns the disputes module surface contract in Ownership `disputes`. Planned Rust target: `src/disputes/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 661. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `competing_claim`, `court_order_reference`, `dispute_resolution`, `disputed_quantity`, `disputed_title`, `fraudulent_transfer_claim`, `resolution_evidence`, `restriction_request`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Authorized parties and adjudicating evidence
   ↓
disputes module surface
   ↓
Ownership dispute register
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible disputes records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by applicable source edition, role, effective period and scoped owner ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Minimize retained personal data and keep independent authority receipts separated from upstream proposals.

# Errors

Use typed WrongCapacity / MissingOwnerReceipt / Disputed / UnresolvedQualification outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `case_ref`, `interest_ref`, `disputed_units`, `status`, `decision_ref`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D138-E](../../OWNERSHIP-ACCEPTANCE-138.md#d138-e) (NotRun). Keep qualified undisputed records stable when partial receipt, restriction or contested evidence arrives. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L661) declares this planned path. Nothing here asserts implemented behavior. Extend [D138-E](../../OWNERSHIP-ACCEPTANCE-138.md#d138-e) using only scoped synthetic fixtures:

From 60 units identify confirmed scoped interests of 25 and 20 and a disputed residual 15. A competing claim to 15 cannot distribute those units or change verified interests.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
