# Batch 228 - Actual consumer call-site qualification: Costing
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.
Search `.allocate(` in rust/crates/domains/costing/src: nine entries, one match, no skipped entries, traversal complete. Workspace-wide search first page only: ten entries, no matches, skipped adapters/database/DATABASE-DESIGN.md (search_blob_budget), cursor 0.0.2.5. No workspace-wide completeness claim.
Source: rust/crates/domains/costing/src/basis_apportionment.rs, blob fb63f1a0b27fa15d5789731628611e28a5be899f. Read first 12000 of 13602 characters; production functions visible; test tail pending offset 12001.
## Actual calls in apportion
- WP01: total_cost.allocate(&weights, PLACES), PLACES=6. Positive basis gates allocation. Equal weights with total 0.000002 expose negative residual nontermination by static reasoning. Signed conservation and termination required.
- WP01: weights[position].over(&basis_total), Money::sum(&weights), plus/minus. Original signed weights determine denominator, but allocator clamps negative weights; proportions can diverge from allocated shares. Costing must decide and validate weight policy before calling Common; use same effective weights for both operations.
- WP02: amount(payload, total_cost) propagates errors; amount(centre, basis.key).unwrap_or_else(|_| Money::zero()) collapses errors into zero. Preserve intentional absent basis behavior separately from malformed input. Store amount/stored_amount/wire are observed adapter calls, not yet inspected implementations.
- WP02: total_cost, total_apportioned, unapportioned persisted with to_fixed(6); nested rows use wire. Preserve existing wire contract and reconcile rounding boundary explicitly.
- Records::create follows arithmetic; no claim of ledger posting or transaction semantics. No source edits.
## Acceptance specifications (not executed)
Equal weights with 0.000002; negative total; mixed weights [-1,2,3]; all-zero basis remains unapportioned; absent versus malformed basis; six-decimal conservation; no record creation on rejected inputs. Preserve existing test fixtures; inspect remaining test tail and store helpers before migration approval.
## Boundaries
Common owns arithmetic, Costing owns allocation policy, store owns persistence adapter, Ledger Core owns authoritative posting. No new dependency edges, no new FC identifiers, no gate closure. Accounting independent. Continue scoped consumer searches and resolve skipped entries before coverage claims. G1-G7 and E1-E6 remain open.
