<!-- Artifact Signature Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the artifact signature binding contract for Reporting `artifacts/verification`. The pinned owner design declares `src/artifacts/verification/artifact_signature_binding.rs` at line 2052.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Document or dashboard presentation cannot alter exact underlying facts, provenance or sign; visible rounding is marked separately. Preserve approved structured mapping, accessibility and privacy for each output. Validate artifact signature binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Integration

~~~text
pinned composed dataset and authorized presentation profile
   ↓
Artifact Signature Binding
   ↓
rendered report, dashboard or interchange artifact
~~~

# Scalability

No semantic limit is imposed on eligible artifact signature binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FormatUnsupported`, `DataMappingMissing`, `CoverageIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ArtifactId`, `DatasetSnapshot`, `TemplateEdition`, `Locale`, `FormatEdition`, `CanonicalValueRef`, `RenderedRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Render exact 123456789012345678901.550001 under two display locales. Original exact data and source links remain unchanged; a protected field removed from display is also absent from export metadata. In the artifact signature binding projection verify: Document or dashboard presentation cannot alter exact underlying facts, provenance or sign; visible rounding is marked separately. No owner state changes when inspecting the result.
