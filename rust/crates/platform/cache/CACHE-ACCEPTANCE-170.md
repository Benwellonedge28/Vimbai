# Ownership

This file owns acceptance for 1,016 new Cache file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

[Legacy cache](src/cache.rs) takes time from the request and uses compatibility defaults for TTL and maximum size. Preserve existing wire behavior; the qualified path uses explicit operational policy and current scope, and never treats an entry as source truth. Cache misses or evictions cannot erase original records.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Cache qualification and recovery
   ↓
scoped read consumers and semantic authorities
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

## Handoff qualification

Independently observe the published cache generation and authoritative data cut. In C03 pause a generation-7 loader, invalidate it and finish the delayed loader after generation 8 is published; require the cache to keep generation 8 and the authoritative source unchanged. For C01/C07 distinguish a source-backed result from cache unavailability and measured zero from missing telemetry.

Pinned owner: `rust/crates/platform/cache/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## C01

**NotRun.** Disable shared cache during a report lookup. A supported authoritative path still produces the same result; cache unavailability is not a zero balance.

## C02

**NotRun.** Same logical key in two Books yields two independent results. Revocation before lookup invalidates access even if cached entry remains fresh, without exposing titles or entry existence.

## C03

**NotRun.** Invalidate generation 7 during refill. A delayed generation-7 payload cannot repopulate generation 8 even if its TTL has not elapsed.

## C04

**NotRun.** A 600-item tenant workload hits its configured budget; another tenant can still load. Evicted values remain available at their source, and duplicate lookup does not duplicate refresh work.

## C05

**NotRun.** A cached paid or entitled label remains after owner revocation. Refuse protected action and read; a lookup for confirmed settlement uses owner records, not cache.

## C06

**NotRun.** Archive checksum passes but original source edition is retired: keep quarantined or discard derived entry; do not extend its freshness or reissue any financial write.

## C07

**NotRun.** A cache reports no hits after telemetry ingestion failed. Show unknown rather than verified zero and expose no key material in the diagnostic.
