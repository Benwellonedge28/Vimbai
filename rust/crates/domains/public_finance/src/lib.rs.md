<!-- Public Finance crate root; planned design only, no implementation claimed. -->

# Ownership

This file owns the crate root of the proposed `vimbai_service_public_finance` package: the crate attributes, the module declarations and the public re-exports. It declares the 119 top-level modules the master lists directly below it, from `foundation` to `verification`, and no others. These modules are in the master but have no specification directory yet, so they are not ready to implement: `persistence`. The [master](../PUBLIC-FINANCE-DESIGN.md) declares `src/lib.rs` at line 397. The target is not implemented.

# Does not own

It owns no fiscal rule, record or calculation. Budgeting owns budget consumption, Treasury owns cash execution, Accounting owns recognition and `kernel/ledger-core` alone posts (ADR-002). The root does not re-export another domain's types.

# Invariants

- Export only interfaces a child module has approved. A child stays private until its own specification marks it public.
- Depend on another domain through a contract, never by importing its crate (rule R5 in [the dependency rules](../../../../../docs/architecture/dependency-rules.md)).
- Importing the crate grants no fiscal authority and starts no reservation, release or payment.

# Integration

```text
crates/common values and the store interface
    ↓
Public Finance crate root
    ↓
applications that compose the domain
```

# Scalability

The root holds no data and starts no work, so its cost does not grow with records. No semantic limit is imposed by the crate root; each child module states its own budgets.

# Determinism

Importing the crate reads no clock, locale, environment variable, file or network, and changes no state. The exported surface depends only on the source revision and declared features.

# Resource safety

The root carries `#![forbid(unsafe_code)]`, which `cargo run -p xtask -- safety` checks for every crate root. It allocates nothing and holds no global mutable state.

# Errors

The root defines no error of its own. It re-exports each child module's typed errors unchanged and does not flatten them into text.

# Serialization

The root defines no wire format. Published formats belong to `contracts/` at the repository root (ADR-003).

# Testing

**Proposed; NotRun.**

- The crate compiles with every listed module declared exactly once, and `xtask safety` accepts its root.
- `xtask boundaries` reports no import of another domain.
- Importing the crate in an empty test writes no record and issues no store call.

Domain behaviour is covered by the [acceptance cases](../PUBLIC-FINANCE-ACCEPTANCE-152.md), not here.
