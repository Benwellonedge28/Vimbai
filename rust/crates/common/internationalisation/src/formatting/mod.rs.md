## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Numbers and amounts in a language's writing.

<!-- Src Formatting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `context.rs`, `options.rs`, `patterns.rs`, `result.rs`. The pinned owner design declares `src/formatting/mod.rs` at line 1256.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Format only a typed input using explicit locale and purpose. Keep display/range endpoints outside any financial, measurement, date or identifier mutation path. Export the declared local interfaces: `context.rs`, `lists/`, `measurements/`, `monetary/`, `numbers/`, `options.rs`, `patterns.rs`, `ranges/`, `result.rs`, `temporal/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `context.rs`, `options.rs`, `patterns.rs`, `result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
typed value or original candidate text
   ↓
Src Formatting interface composition
   ↓
presentation and domain review
~~~

# Scalability

No semantic limit is imposed on valid formatting public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact input and qualified locale, currency or unit. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound parser tokens and output allocation; no silent truncation or partial strict success. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `AmbiguousInput`, `InvalidSyntax`, `UnsupportedPrecision`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `inputKind`, `exactValueRef`, `localeSnapshot`, `sourceSpan`, `evidenceRef`, `status`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Exact presentation and parsing (NotRun). Format 123456789012345678901.550001 under two fixture locales. Canonical bytes are identical. Ambiguous locale or currency gives candidates; trailing unconsumed content fails strict parsing. For this module, compare closure over `context.rs`, `options.rs`, `patterns.rs`, `result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
