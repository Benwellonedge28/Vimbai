# Ownership

This file owns the allocation module surface contract in Investment `allocation`. Planned Rust target: `src/allocation/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 632. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `actual_allocation`, `allocation_constraints`, `allocation_drift`, `allocation_model`, `asset_class_allocation`, `currency_allocation`, `dynamic_allocation`, `geographic_allocation`, `sector_allocation`, `strategic_allocation`, `tactical_allocation`, `target_allocation`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Qualified valuation and approved allocation models
   ↓
allocation module surface
   ↓
Investment allocation views
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible allocation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, measure revision then compatible instrument or segment ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded authorized observation pages, and keep inaccessible or stale data out of qualified outputs.

# Errors

Use typed Incomparable / DenominatorUndefined / EvidenceMissing / CoverageIncomplete outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `portfolio_ref`, `measure`, `dimension`, `target`, `actual`, `as_of`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

Retain [D139-C](../../INVESTMENT-ACCEPTANCE-139.md#d139-c) for related regression evidence. The primary module fixture is [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) (NotRun). Remove one value or change basis while matching display totals; qualify only comparable covered results. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L632) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) using only scoped synthetic fixtures:

Compare fully covered USD35 against USD100 with a 30% allocation ceiling. Report 35% concentration and five percentage points over limit; missing denominator is unresolved. No holding changes.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
