# Ownership

This file owns acceptance for 1,012 new Wire file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

The master prints 17 descendants under a file-shaped directory name. This overlay maps their directory to the valid `src/http/` while preserving the [flat HTTP adapter](src/http.rs) and its legacy JSON Value responses. No source move is approved by this design. Add qualified interfaces and run compatibility checks before moving the sole live root atomically.

- `src/http/mod.rs` (planned, held; no companion admitted at this pin) overlaps [http.rs](src/http.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.

Reconciliation rule: suite cases are restored proposed acceptance, not approval or execution evidence. Pinned source rust/crates/adapters/wire/src/http.rs:9 establishes compatibility baseline; all named cases remain NotRun.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Wire qualification and recovery
   ↓
authorized document, Wire and Accounting consumers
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

File-specific proposed acceptance (NotRun): Preserve the single active flat HTTP source and JSON-value compatibility. A synthetic versioned record distinguishes exact zero, missing and null with no asserted owner write; planned nested roots remain held until ownership and compatibility are resolved.

## W01

**NotRun.** An unsupported required schema returns its typed incompatibility without a side effect or a misleading successful response.

## W02

**NotRun.** Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted.

## W03

**NotRun.** The final chunk is missing; keep the received range staged and resume the rest. No partial amount is treated as a complete record.

## W04

**NotRun.** Lost reply after commit: resolve using original ID and authorized owner reference; no new posting or inferred failure from transport timeout.

## W05

**NotRun.** Export a redacted receipt to an authorized reader, excluding private hidden fields. Correcting the original invalidates any approval bound to the prior extraction edition.

## W06

**NotRun.** An event subscriber acknowledges delivery but no independent application evidence exists. Wire reports delivered-to-transport and not applied, without a duplicate issue.
