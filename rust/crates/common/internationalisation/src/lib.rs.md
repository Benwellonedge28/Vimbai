## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate root. Languages are data in a register; numbers and amounts are written from exact text with every digit; a number is read back strictly; messages are words with typed values. No floating point, clock, file, network or system language is read.

<!-- Internationalisation crate root; planned design only, no implementation claimed. -->

# Ownership

This file owns the crate root of the proposed Internationalisation crate: the crate attributes, the module declarations and the public re-exports. It declares the 37 modules in section 75 of the master, from `foundation` to `verification`, and no others. These modules are in the master but have no specification directory yet, so they are not ready to implement: `preferences`, `terminology`, `resolution`, `validation`, `compatibility`, `diagnostics`, `verification`. The [master](../INTERNATIONALISATION-DESIGN.md) declares `src/lib.rs` at line 400. The target is not implemented.

# Does not own

It owns no locale data, translation or formatting rule; those belong to its child modules. Money, identifiers and hashing stay in `crates/common` (ADR-003). It selects no tax, legal or accounting treatment from a language or region.

# Invariants

- Export only approved interfaces; implementation details stay private.
- Keep the dependency-neutral boundary in section 76 of the master. Rule R10 in [the dependency rules](../../../../../docs/architecture/dependency-rules.md) allows it `vimbai_common` and other specialist crates, nothing else.
- **Location settled:** [ADR-019](../../../../../docs/decisions/ADR-019-specialist-common-crates.md) makes this a specialist crate. It may depend on `vimbai_common` and other specialist crates only (rule R10).

# Integration

```text
explicit locale, script and data-version inputs
    ↓
Internationalisation crate root
    ↓
consumers that format or parse user-facing text
```

# Scalability

The root holds no data and starts no work, so its cost does not grow with records. No semantic limit is imposed by the crate root; each child module states its own budgets.

# Determinism

Importing the crate reads no clock, locale, environment variable, file or network, and changes no state. The exported surface depends only on the source revision and declared features.

# Resource safety

The root carries `#![forbid(unsafe_code)]`, which `cargo run -p xtask -- safety` checks for every crate root. It allocates nothing and holds no global mutable state.

# Errors

The root defines no error of its own. It re-exports each child module's typed errors unchanged, so an unsupported locale stays distinct from malformed input.

# Serialization

The root defines no wire format. Locale identifiers and dataset versions are serialised by the modules that own them.

# Testing

**Proposed; NotRun.**

- The crate compiles with every listed module declared exactly once, and `xtask safety` accepts its root.
- `xtask boundaries` recognises the crate and reports no internal dependency.
- Importing the crate under two different host locales gives the same exported behaviour.

Language behaviour is covered by the [acceptance cases](../ACCEPTANCE-148.md), not here.
