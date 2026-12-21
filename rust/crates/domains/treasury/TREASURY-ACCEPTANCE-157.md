# Ownership

This file owns acceptance for 642 new Treasury file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Current [cash management](src/cash_management.rs) saves two local account updates before the completed movement record. Preserve legacy views while requiring atomic owner evidence and recovery on qualified routes. An internal status does not send money or prove external settlement. [Sovereign Treasury](src/sovereign_treasury.rs) updates a position keyed by country; preserve explicit years and historic position views without overwriting authoritative observations.

- `src/cash_management/mod.rs` (planned; not in the current draft) overlaps [cash_management.rs](src/cash_management.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/cash_optimization/mod.rs` (planned; not in the current draft) overlaps [cash_optimization.rs](src/cash_optimization.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/debt_management/mod.rs` (planned; not in the current draft) overlaps [debt_management.rs](src/debt_management.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/foreign_exchange/mod.rs` (planned; not in the current draft) overlaps [foreign_exchange.rs](src/foreign_exchange.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/petty_cash/mod.rs` (planned; not in the current draft) overlaps [petty_cash.rs](src/petty_cash.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/sovereign_treasury/mod.rs` (planned; not in the current draft) overlaps [sovereign_treasury.rs](src/sovereign_treasury.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/treasury_analytics/mod.rs` (planned; not in the current draft) overlaps [treasury_analytics.rs](src/treasury_analytics.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/treasury_compliance/mod.rs` (planned; not in the current draft) overlaps [treasury_compliance.rs](src/treasury_compliance.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/treasury_management/mod.rs` (planned; not in the current draft) overlaps [treasury_management.rs](src/treasury_management.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/treasury_policy/mod.rs` (planned; not in the current draft) overlaps [treasury_policy.rs](src/treasury_policy.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/treasury_reporting/mod.rs` (planned; not in the current draft) overlaps [treasury_reporting.rs](src/treasury_reporting.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `src/treasury_risk/mod.rs` (planned; not in the current draft) overlaps [treasury_risk.rs](src/treasury_risk.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Treasury qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic accounts and connectors. No live bank call, funds instruction, trade, remittance, filing, posting or provider interaction.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Under Q a newer fiscal version does not overwrite the previous one, and independently matching USD 100 amounts from the wrong period fail reconciliation. Read views do not prove settlement or posting. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## K

**NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt.

## L

**NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available.

## M

**NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization.

## N

**NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge.

## P

**NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately.

## Q

**NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile.

## R

**NotRun.** A recorded internal movement updates a fixture's scoped accounts but its receipt response is lost. Reconcile original operation once; no bank transfer occurred and no second cash record is created.

## S

**NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity.

## T

**NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile.
