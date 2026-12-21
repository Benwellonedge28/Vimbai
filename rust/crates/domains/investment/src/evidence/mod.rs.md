# Ownership

This file owns the evidence module surface contract in Investment `evidence`. Planned Rust target: `src/evidence/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 1048. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `approval_evidence`, `custody_evidence`, `investment_evidence`, `market_data_reference`, `ownership_evidence`, `provenance`, `transaction_evidence`, `valuation_evidence`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Authorized source owners
   ↓
evidence module surface
   ↓
Investment evidence index
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible evidence records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by durable cause sequence then scoped original operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues, preserve owner stages and release storage locks before owner lookup.

# Errors

Use typed AuthorityExpired / StaleRevision / OwnerUnavailable / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `evidence_ref`, `kind`, `scope`, `source_rev`, `qualification`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) (related regression evidence; primary module case: [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b)) (NotRun). Inject lost reply and revoke authority, preserving historic snapshots and one applied effect. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L1048) declares this planned module, not an active implementation. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using isolated synthetic fixtures only.

Qualify independent USD40 cash and six of ten custody receipts separately. Evidence for one cannot qualify the four missing custody observations or establish posting.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
