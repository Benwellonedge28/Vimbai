# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/payments/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/Cargo.toml)

**Git blob:** `a41e4cf404ad00c904ee6f2d0a00e496db70b525` · 400 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Exact tender observation dependency

### Ownership

This file owns Common exact amount handling for scoped receipt observations.

### Does not own

This file does not own payment execution, allocation or provider settlement.

### Invariants

Retain exact amounts and original observation identity. Equal values cannot collapse distinct imports, and unsupported precision cannot qualify through rounding.

### Integration

~~~text
synthetic receipt source rows
   ↓
Payments exact-value boundary
   ↓
observation reconciliation
~~~

### Scalability

Stream eligible imports by stable source cursor, not a semantic count cap.

### Determinism

Pin source scope, original IDs, currency and precision; replay preserves rows.

### Resource safety

Reject lossy conversion on qualified paths without mutating existing compatibility reads.

### Errors

UnsupportedPrecision; OriginalObservationConflict.

### Serialization

Serialize exact currency amount and source identity separately. Quarantine invalid amount without coercion.

### Testing

Proposed; NotRun. Import two equal-value rows with distinct source IDs, then replay both; exactly two remain, while malformed precision cannot produce an accepted receipt.

Provenance: pinned owner source, line 11; original design case `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#M`.
