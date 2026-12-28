# standards/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Standards interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `standard_reference.rs`, `standard_version.rs`. The pinned owner design declares `src/standards/mod.rs` at line 758.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Resolve external syntax/code only against the named edition and approved mapping. Unsupported or ambiguous codes are not default measurements. Export the declared local interfaces: `standard_reference.rs`, `standard_version.rs`, `ucum/`, `unece_rec20/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `standard_reference.rs`, `standard_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Src Standards interface composition
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid standards public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Alias and edition (NotRun). Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. For this module, compare closure over `standard_reference.rs`, `standard_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
