# Batch 153 — Jurisdiction, classification and standards prerequisites

Archive-based assessment; no fresh source retrieval. Seven original anchors, six distinct consumers. All remain open.

## FC-199 — Common identifiers

Original: | FC-199 `src/jurisdiction/identity/authority.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 111 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Authority identity is namespaced and distinct from legal competence; require authority evidence and namespace FC-054. Acceptance: Same local ID in two namespaces stays distinct; unknown competence is not permission. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-205 — Common identifiers

Original: | FC-205 `src/jurisdiction/territory/relationships.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 111 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Territory edges reference stable typed endpoints; relationship kind and validity are explicit; reject cycles only for relations defined as acyclic. Acceptance: Containment cycle fails; overlapping jurisdiction does not imply containment. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-206 — Common temporal

Original: | FC-206 `src/jurisdiction/validity/bitemporal.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | 111 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove Common temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-079 `src/temporal/interval.rs`. Use independent effective and recorded intervals, with FC-076 instant and explicit cutoff; competing claims remain ambiguous. Acceptance: Retroactive claim not visible before recorded cutoff. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-221 — Common identifiers

Original: | FC-221 `src/classification/schemes/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 112 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Scheme identity is namespaced, not a label or classification code; require FC-054 namespace. Acceptance: Same code in different schemes stays distinct. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-221 — versions

Original: | FC-221 `src/classification/schemes/identity.rs` | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | 112 | Bind exact export of FC-140 `src/primitives/versions/mod.rs`; prove versions semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-058 `src/primitives/versions/representation.rs`. Edition identity is immutable; no lexical ordering of edition labels; comparison requires FC-059 and declared succession. Acceptance: Two editions with same label cannot silently merge. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-226 — Common temporal

Original: | FC-226 `src/standards/editions/validity.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | 113 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove Common temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-079 `src/temporal/interval.rs`. Edition validity is separate from adoption and publication; use explicit boundary convention and FC-075 civil date or FC-076 instant as appropriate. Acceptance: Adjacent half-open intervals do not overlap; publication does not imply adoption. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-227 — Common identifiers

Original: | FC-227 `src/standards/identity/issuers.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 113 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Issuer identity is stable and namespaced; issuer identity does not establish authority or authenticity. Acceptance: Identical issuer display names do not merge distinct identities. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## Reference verification

1386 synthetic selection comparisons passed across six permutations, 21 effective points and 11 knowledge cutoffs. Overlap returns both candidates, not an invented winner. Model assumes immutable claims, half-open effective intervals and recorded start only; no supersession or legal authority certification. Not Rust tests. Cumulative phase 27/312; all anchors open.
