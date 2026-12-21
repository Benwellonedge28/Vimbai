# Ownership

This file owns the compatibility module surface contract in Investment `compatibility`. Planned Rust target: `src/compatibility/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 1113. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `deprecation_policy`, `legacy_exports`, `legacy_requests`, `legacy_responses`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Legacy requests and responses
   ↓
compatibility module surface
   ↓
Existing consumers and new qualified views
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible compatibility records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by recorded scope, source revision and stable mapping or query key. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep isolated migration output, bounded pages, owner receipt checks and reproducible fixtures.

# Errors

Use typed MappingMismatch / CursorInvalid / EvidenceMissing / NotRun outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `wire_schema`, `scope`, `source_ref`, `legacy_value`, `qualification`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-H](../../INVESTMENT-ACCEPTANCE-139.md#d139-h) (NotRun). Preserve totals while substituting wrong stable issue or source; block qualified activation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L1113) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-H](../../INVESTMENT-ACCEPTANCE-139.md#d139-h) using only scoped synthetic fixtures:

Preserve the exact legacy export shape even when a substituted target issue prevents qualification. Keep old reader and stored bytes unchanged.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
