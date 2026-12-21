<!-- Src Auctions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `auction.rs`, `auction_closure.rs`, `auction_lot.rs`, `auction_method.rs`, `award_confirmation.rs`, `bid.rs`, `bid_revision.rs`, `bid_validation.rs`, `bidding_window.rs`, `eligibility_reference.rs`, `failed_auction.rs`, `order_conversion.rs`, `participant_reference.rs`, `reserve_price_reference.rs`, `winning_bid.rs`. The pinned owner design declares `src/auctions/mod.rs` at line 1493.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `auction.rs`, `auction_closure.rs`, `auction_lot.rs`, `auction_method.rs`, `award_confirmation.rs`, `bid.rs`, `bid_revision.rs`, `bid_validation.rs`, `bidding_window.rs`, `eligibility_reference.rs`, `failed_auction.rs`, `order_conversion.rs`, `participant_reference.rs`, `reserve_price_reference.rs`, `winning_bid.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `auction.rs`, `auction_closure.rs`, `auction_lot.rs`, `auction_method.rs`, `award_confirmation.rs`, `bid.rs`, `bid_revision.rs`, `bid_validation.rs`, `bidding_window.rs`, `eligibility_reference.rs`, `failed_auction.rs`, `order_conversion.rs`, `participant_reference.rs`, `reserve_price_reference.rs`, `winning_bid.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved commercial rules and authorized scoped bid intake
   ↓
Src Auctions interface composition
   ↓
auction award and shared order conversion
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lot and qualified bid order under pinned rules. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for auction/lot ID, exact bid amount/currency, immutable cutoff and award receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Auction close, award and sale. Two bid records arrive in reverse delivery order, one tied and one late at the closing instant. Apply pinned tie rules to eligible bids only; a reserve shortfall yields no award. Approved award may convert once to a Sales order. An award or local payment label never posts. For this module, compare closure over `auction.rs`, `auction_closure.rs`, `auction_lot.rs`, `auction_method.rs`, `award_confirmation.rs`, `bid.rs`, `bid_revision.rs`, `bid_validation.rs`, `bidding_window.rs`, `eligibility_reference.rs`, `failed_auction.rs`, `order_conversion.rs`, `participant_reference.rs`, `reserve_price_reference.rs`, `winning_bid.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
