# Ownership

This file owns acceptance for 888 new Gateway file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

The existing [Rust gateway middleware](src/gateway.rs) supports local engine admission and delegates membership to its owning service. The [address map](src/addresses.rs) represents published prefixes and the runtime profile. Preserve the current routes and qualified owner dependencies; a registered path alone does not establish readiness, permission or commitment.

Reconciliation rule: suite cases are restored proposed acceptance, not approval or execution evidence. Pinned source rust/crates/adapters/gateway/src/gateway.rs:69 establishes compatibility baseline; all named cases remain NotRun.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Gateway qualification and recovery
   ↓
authorized runtime and owning service consumers
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live provider contacts, unrelated disclosures or modification of authoritative financial data.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

File-specific proposed acceptance (NotRun): Published catalogue membership and local availability are separate observations. A synthetic profile omits one catalogue route: the availability view marks the route unsupported and does not infer execution from the catalogue entry.

## G01

**NotRun.** A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready.

## G02

**NotRun.** An authenticated paid user no longer belongs to the requested Book. Refuse the protected request and reveal no protected metadata.

## G03

**NotRun.** An exact amount survives a round trip; HTTP success without an independently scoped owner receipt remains accepted only.

## G04

**NotRun.** Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write.

## G05

**NotRun.** An extraction payload contains a suggested journal. The adapter hands off review evidence only; no action without owner approval and qualified receipt.

## G06

**NotRun.** A missing health result leaves readiness unknown. A scoped fixture reaches its configured budget without blocking another tenant or silently truncating committed records.
