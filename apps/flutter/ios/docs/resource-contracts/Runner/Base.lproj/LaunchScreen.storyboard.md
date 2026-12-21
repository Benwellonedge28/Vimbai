# Ownership

This file owns the native iOS launch-screen storyboard shown before the Flutter surface is available.

Pinned source: [apps/flutter/ios/Runner/Base.lproj/LaunchScreen.storyboard](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/Runner/Base.lproj/LaunchScreen.storyboard); SHA-256 `857e61203b3deafb05766d8fcda898b86a7cb6f3d5e385ecc9926c4d698215e9`. This is a documentary contract, not an executable change.

# Does not own

This file does not own session activation, financial state, app startup completion or Flutter navigation.

# Invariants

- Info.plist declares LaunchScreen. Initial controller contains a centered LaunchImage on a white background; preserve a passive static startup surface.
- No customer data, authorization or network request is derived from this resource.
- Ensure referenced image resolves across variants and constraints remain valid.
- The documentary companion remains in the owning platform resource-contract tree, not inside an asset catalogue or compiler resource directory.

# Integration

```text
iOS launch lifecycle and compiled asset catalog
   ↓
LaunchScreen storyboard
   ↓
native pre-Flutter launch surface
```

Existing owner contracts: [apps/flutter/ios/IOS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/IOS-DESIGN.md); [apps/flutter/ios/Runner/Info.plist.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/Runner/Info.plist.md).

# Scalability

No semantic limit is imposed on eligible device sizes and display scale factors; use native layout and asset resolution rather than fixed device lists.

# Determinism

Pin storyboard XML, asset edition, Info.plist and SDK; view hierarchy is stable while startup timing is measured, not guaranteed.

# Resource safety

No customer records in static visuals; do not execute launch tasks or access network from this surface.

# Errors

Missing asset, invalid constraint, missing launch controller and compile failure are distinct.

# Serialization

Preserve XML scene/controller IDs, references, constraints and asset name; evidence records build SDK and resource validation.

# Testing

Proposed acceptance (NotRun): Compile fixture referencing a missing LaunchImage variant, then validate the original in the same SDK. Missing resource must not masquerade as a successful Flutter boot.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
