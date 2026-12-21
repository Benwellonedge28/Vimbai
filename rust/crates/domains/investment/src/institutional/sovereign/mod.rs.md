# Ownership

This file owns the institutional / sovereign module surface contract in Investment `institutional/sovereign`. Planned Rust target: `src/institutional/sovereign/mod.rs`. See pinned [Investment design](../../../INVESTMENT-DESIGN.md) at source line 868. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `development_portfolio`, `future_generations_portfolio`, `sovereign_investment_monitoring`, `sovereign_portfolio`, `stabilization_portfolio`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Authorized Public Finance and fund owners
   ↓
institutional / sovereign module surface
   ↓
Sovereign investment views
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible institutional/sovereign records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by authorized profile revision, period and stable holder or portfolio ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Minimize restricted user and institution data; profile changes cannot create effects on owner state.

# Errors

Use typed ScopeDenied / UnresolvedOwnership / IncompleteCoverage / UnsupportedProfile outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `fund_ref`, `scope`, `mandate_ref`, `period`, `edition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-F](../../../INVESTMENT-ACCEPTANCE-139.md#d139-f) (NotRun). Switch view while holding title and permission state constant; verify no grant or new movement. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L868) declares this planned module, not an active implementation. Extend [D139-F](../../../INVESTMENT-ACCEPTANCE-139.md#d139-f) using isolated synthetic fixtures only.

Move between two synthetic fund presentation views only. Equal position values do not merge restricted portfolios or authorize draw, exchange, or Treasury posting.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
