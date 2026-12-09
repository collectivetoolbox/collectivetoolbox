# Dependencies, `vendor/`, and Licensing

### Dependencies & `vendor/`
- **`vendor/ctb-vendored/`**: Auto-updated from crates.io. May be referenced, never edited.
- **`vendor/upstream-for-reference/`**: For reference and generating diffs only; never update, use, or compile these files. Active patched copies live in the enclosing `vendor/` folder.
- **Other `vendor/` folders**: Limited patches are acceptable when necessary.
- **Adding vs. updating dependencies**: Adding new dependencies not already in the repository is discouraged unless specifically requested by your operator.
  - You may propose new dependencies, but must ask before adding them (CI runs offline; the operator vendors changed dependencies before pushing).
  - Version bumps of existing dependencies—especially when `cargo-deny` reports a security advisory—are encouraged and do not require approval.
  - If you want to run a local build offline for testing (either offline or online is acceptable for general development), but the vendored dependencies folder is outdated, stop and report back to the operator. Do **not** revert dependency changes to force it to run anyway.
- Runtime dependencies other than kernel and optional display server are not permitted.


### Licensing & Attribution
- **Licensing & attribution**:
  - Never delete license blocks or copyright headers. If you reuse algorithms or code from another file, include a comment noting the source.
  - All dependencies (including build-time dependencies, linked libraries, and sysroots) MUST be under AGPL-3+-compatible licenses.
  - Pre-compiled binaries are prohibited, with rare exceptions: the `v86` VM and `tsc` compiler precompiled in the CI Docker image, and blobs not yet filtered out from `vendor/ctb-vendored`.

