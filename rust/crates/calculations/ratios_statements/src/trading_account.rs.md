# Trading account compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [accounting/src/trading_account.rs](../../../domains/accounting/src/trading_account.rs.md), which had the same sum and is the one in use.

Pinned source: [rust/crates/calculations/ratios_statements/src/trading_account.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/trading_account.rs). Git blob `02ea62d83cd14a1c43d031308f21473440b911f6`.

**Observed at the pin.** generate_trading_account net sales less returns, COGS including opening/purchases/carriage/wages/overhead less closing, gross result and two-place percent with zero guard.

**Implementation and preservation contract.** Preserve raw subtotals and possible negative gross without effect on inventory or ledger.

**Acceptance and floor.** Pinned net480000 COGS340000 gross140000 margin29.17 percent closing45000; zero net sales returns zero percentage.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Trading account compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of trading account. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/trading_account.rs`, line 7. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate_trading_account net sales less returns, COGS including opening/purchases/carriage/wages/overhead less closing, gross result and two-place percent with zero guard. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Trading account compatibility and qualified results
   ↓
Scoped trading account compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned net480000 COGS340000 gross140000 margin29.17 percent closing45000; zero net sales returns zero percentage. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
