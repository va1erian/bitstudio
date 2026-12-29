# Agent conventions

Read this and [docs/architecture.md](docs/architecture.md) before writing code.
These are the lazyOS standards applied to this repository.

- **Files stay under 500 lines.** Split by responsibility before that.
- **Small functions with one job**, descriptive names, and types that make
  invalid states unrepresentable. Match the surrounding style.
- **Comments explain why**, not what. Public items have doc comments.
- **No `unsafe`**, no dead code, no speculative abstraction, no ignored tests.
- **Untrusted input never panics**: sources, projects, images and ROMs are
  validated, and problems are reported with a position.
- **One way to do it.** Language features are lowered in `rivet-compiler`;
  library behaviour is written in Rivet, in the prelude. A backend only
  implements MIR and the HAL.
- **Hardware facts are cited**, never remembered: name the document or the
  emulator source file a register value or a header field comes from.
- **Evidence over assertion.** Compiled code is checked by running it, and
  graphics by looking at pixels. Do not claim something works from source alone.
- Agents share this machine: build with `CARGO_BUILD_JOBS=6`.

Before every commit:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python tools/check_file_length.py
```

A change that only touches an example game (`examples/`) does not need the whole test
suite: leave that to the CI.

Review the whole diff of every pull request you work on, whoever opened it, before it is
marked ready or merged:

- Do it unprompted, as soon as the work is pushed. Never ask whether to run it, offer it
  for later or wait to be told.
- Run a code review over it (`/code-review high <pull request>` in Claude Code), also
  when all checks are green, and again, just as unprompted, after larger changes.
- Try what the review suspects, on every console the change touches and at the limits
  it promises: full blanks, full lists, the largest maps.
- Fix what it finds, with a test that fails without the fix, or say in the pull
  request why it stays.
