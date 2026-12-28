## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: dates, amounts with codes and measurements are not read from text yet.

<!-- Src Parsing Temporal interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ambiguity.rs`, `date_candidates.rs`, `month_names.rs`, `time_candidates.rs`. The pinned owner design declares `src/parsing/temporal/mod.rs` at line 1375.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Return an inspectable parse candidate or typed issue. Require full consumption and explicit selection when multiple meanings remain; successful parse is not approval. Export the declared local interfaces: `ambiguity.rs`, `date_candidates.rs`, `month_names.rs`, `time_candidates.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `ambiguity.rs`, `date_candidates.rs`, `month_names.rs`, `time_candidates.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
typed value or original candidate text
   ↓
Src Parsing Temporal interface composition
   ↓
presentation and domain review
~~~

# Scalability

No semantic limit is imposed on valid parsing / temporal public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact input and qualified locale, currency or unit. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound parser tokens and output allocation; no silent truncation or partial strict success. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `AmbiguousInput`, `InvalidSyntax`, `UnsupportedPrecision`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `inputKind`, `exactValueRef`, `localeSnapshot`, `sourceSpan`, `evidenceRef`, `status`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Exact presentation and parsing (NotRun). Format 123456789012345678901.550001 under two fixture locales. Canonical bytes are identical. Ambiguous locale or currency gives candidates; trailing unconsumed content fails strict parsing. For this module, compare closure over `ambiguity.rs`, `date_candidates.rs`, `month_names.rs`, `time_candidates.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
