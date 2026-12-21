# Ownership

This file owns the Xcode macOS app icon asset catalogue manifest, binding declared idiom/size/scale slots to the existing image files.

Pinned source: [apps/flutter/macos/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/macos/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json); SHA-256 `bc6ba8105ca69651aeeb77358851590de295dca04681a1d58c0f449641c242f3`. This is a documentary contract, not an executable change.

# Does not own

This file does not own image artistic content, application identity authorization, runtime rendering, platform signing or release acceptance.

# Invariants

- Current manifest has 10 image slots and info version 1/author xcode. Preserve slot identity and exact case-sensitive filenames; repeated filename across compatible slots is intentional when declared.
- The mac idiom uses logical size/scale pairs; shared images such as app_icon_32.png may represent different compatible slots.
- Validate referenced bytes and dimensions against declared slots; no auto-substitution with a different icon.
- The documentary companion remains in the owning platform resource-contract tree, not inside an asset catalogue or compiler resource directory.

# Integration

```text
packaging source images and selected Xcode platform
   ↓
macOS app icon Contents.json slot mapping
   ↓
Xcode asset compiler and native resource consumer
```

Existing owner contracts: [apps/flutter/macos/macOS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/macos/macOS-DESIGN.md).

# Scalability

No semantic limit is imposed on eligible platform image variants. The current slot inventory is a versioned profile, not a universal semantic limit.

# Determinism

Pin manifest bytes, image digests, dimensions and asset compiler edition; canonical comparison orders slot tuples by idiom/size/scale.

# Resource safety

Resolve only paths inside the asset set; reject path escapes and unreviewed image substitutions; bounded decoding and no customer-derived imagery.

# Errors

Malformed JSON, duplicate conflicting slot, missing image, invalid dimension/scale and unsupported SDK slot are distinct.

# Serialization

Preserve info metadata and declared images objects; record slot tuple, referenced filename, digest and validation disposition; do not duplicate image bytes.

# Testing

Proposed acceptance (NotRun): Compare synthetic 16x16@2x and 32x32@1x sharing the same 32-pixel asset, then replace one with incompatible dimensions. Shared compatible reference passes; mismatched dimensions do not.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
