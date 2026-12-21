<!-- Src Context interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_configuration.rs`, `book_context.rs`, `capacity_configuration.rs`, `configuration_revision.rs`, `configuration_validation.rs`, `costing_configuration.rs`, `costing_context.rs`, `currency_context.rs`, `execution_context.rs`, `materiality_configuration.rs`, `measurement_context.rs`, `methodology_configuration.rs`, `methodology_context.rs`, `operational_context.rs`, `organisation_context.rs`, `precision_configuration.rs`, `production_context.rs`, `reporting_configuration.rs`, `reporting_context.rs`, `resource_configuration.rs`, `variance_configuration.rs`. The pinned owner design declares `src/context/mod.rs` at line 471.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Declare only these mapped child interfaces: `allocation_configuration.rs`, `book_context.rs`, `capacity_configuration.rs`, `configuration_revision.rs`, `configuration_validation.rs`, `costing_configuration.rs`, `costing_context.rs`, `currency_context.rs`, `execution_context.rs`, `materiality_configuration.rs`, `measurement_context.rs`, `methodology_configuration.rs`, `methodology_context.rs`, `operational_context.rs`, `organisation_context.rs`, `precision_configuration.rs`, `production_context.rs`, `reporting_configuration.rs`, `reporting_context.rs`, `resource_configuration.rs`, `variance_configuration.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `allocation_configuration.rs`, `book_context.rs`, `capacity_configuration.rs`, `configuration_revision.rs`, `configuration_validation.rs`, `costing_configuration.rs`, `costing_context.rs`, `currency_context.rs`, `execution_context.rs`, `materiality_configuration.rs`, `measurement_context.rs`, `methodology_configuration.rs`, `methodology_context.rs`, `operational_context.rs`, `organisation_context.rs`, `precision_configuration.rs`, `production_context.rs`, `reporting_configuration.rs`, `reporting_context.rs`, `resource_configuration.rs`, `variance_configuration.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scope and object registry
   ↓
Src Context interface composition
   ↓
costing command and read services
~~~

# Scalability

No semantic limit is imposed on legitimate context module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it. For this module, compare closure over `allocation_configuration.rs`, `book_context.rs`, `capacity_configuration.rs`, `configuration_revision.rs`, `configuration_validation.rs`, `costing_configuration.rs`, `costing_context.rs`, `currency_context.rs`, `execution_context.rs`, `materiality_configuration.rs`, `measurement_context.rs`, `methodology_configuration.rs`, `methodology_context.rs`, `operational_context.rs`, `organisation_context.rs`, `precision_configuration.rs`, `production_context.rs`, `reporting_configuration.rs`, `reporting_context.rs`, `resource_configuration.rs`, `variance_configuration.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
