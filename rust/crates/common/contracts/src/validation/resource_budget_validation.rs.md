## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contracts resource budget validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource budget validation contract in Common Contracts `validation`. Planned Rust target: `src/validation/resource_budget_validation.rs`. See pinned Common Contracts design at source line 1259. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply bounded execution and explicit continuation, no business count cap. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved scoped fixtures and owner evidence
   ↓
Contracts resource budget validation contract
   ↓
Contract readiness checks
~~~

# Scalability

No semantic limit is imposed on valid validation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned fixture/contract edition and stable diagnostic identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated expected results and bounded synthetic workloads; no live owner actions.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CutoffUnknown / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `check_ref`, `scope`, `expected`, `observed`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Validation and workload comparisons (NotRun).** For seeded synthetics, compare serial and parallel native validation and whole/streamed sets against reference result with identical authoritative scopes. Track no-coverage, rejected, indeterminate and qualified states separately before measuring responsiveness. Baseline existing tests and runtime proposed cases use distinct evidence categories. Verify the resource budget validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
