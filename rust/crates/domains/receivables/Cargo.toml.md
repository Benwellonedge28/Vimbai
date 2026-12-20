# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/receivables/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/Cargo.toml)

**Git blob:** `bdd58f84e11b911557513f0a3dc42f3fa741f998` · 531 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Receivables debtor identity storage edge

### Ownership

This file owns the scoped Receivables storage dependency and migration readback contract.

### Does not own

This file does not own Accounting control policy, generalized storage or Ledger posting.

### Invariants

Preserve debtor and item IDs independently of aggregate equality. Activation requires complete source-to-target linkage, not just equal totals.

### Integration

~~~text
archived items and debtor links
   ↓
Receivables storage migration boundary
   ↓
control reconciliation reader
~~~

### Scalability

Compare stable streams keyed by immutable debtor and item ID. An incomplete page blocks activation.

### Determinism

Freeze both snapshots and mapping edition before comparison.

### Resource safety

Preserve old reader authority until coverage and linkage both qualify.

### Errors

DebtorMappingMismatch; MigrationCoverageIncomplete.

### Serialization

Carry separate source/target scopes, exact item linkage, mapping edition and aggregate totals.

### Testing

Proposed; NotRun. Two debtors with USD 100 each are incorrectly swapped in migration. Totals still match, but cutover is refused and the prior reader remains available.

Provenance: pinned owner source, line 11; original design case `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#C`.
