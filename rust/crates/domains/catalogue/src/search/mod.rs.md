<!-- Src Search interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `attribute_search.rs`, `category_search.rs`, `identifier_search.rs`, `multilingual_search.rs`, `search_context.rs`, `search_facet.rs`, `search_filter.rs`, `search_projection.rs`, `search_request.rs`, `search_result.rs`, `search_sort.rs`, `similarity_binding.rs`. The pinned owner design declares `src/search/mod.rs` at line 1587.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Expose these mapped children: `attribute_search.rs`, `category_search.rs`, `identifier_search.rs`, `index_requirements.rs`, `multilingual_search.rs`, `search_context.rs`, `search_facet.rs`, `search_filter.rs`, `search_projection.rs`, `search_request.rs`, `search_result.rs`, `search_sort.rs`, `similarity_binding.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `attribute_search.rs`, `category_search.rs`, `identifier_search.rs`, `multilingual_search.rs`, `search_context.rs`, `search_facet.rs`, `search_filter.rs`, `search_projection.rs`, `search_request.rs`, `search_result.rs`, `search_sort.rs`, `similarity_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
pinned catalogue snapshot and public or scoped search policy
   ↓
Src Search interface composition
   ↓
authorized query and publication review
~~~

# Scalability

No semantic limit is imposed on eligible search module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An authorized result has 501 products on two pages. Revocation mid-query stops protected metadata exposure; a partial result cannot claim 501 verified items. For this module, compare closure over `attribute_search.rs`, `category_search.rs`, `identifier_search.rs`, `multilingual_search.rs`, `search_context.rs`, `search_facet.rs`, `search_filter.rs`, `search_projection.rs`, `search_request.rs`, `search_result.rs`, `search_sort.rs`, `similarity_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
