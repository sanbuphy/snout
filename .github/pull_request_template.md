<!-- Thanks for helping. CONTRIBUTING.md has the rules of the project; this is the short list. -->

What this changes, and why:

-

- [ ] `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings` are clean, and
      `cargo test --release` passes.
- [ ] `python3 scripts/selftest.py` passes — and a check was added there if this fixes a bug.
- [ ] If the scanner or the tree was touched: the byte total of a scan still matches `du -l`.
- [ ] If the interface or the scanner was touched: `snout --bench DemoDisk` shows that no frame
      got slower.
- [ ] Nothing in this pull request carries a path, a user name or a file name of mine — not in
      the diff, and not in a screenshot.
