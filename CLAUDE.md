# CLAUDE.md — oo-python-to-rust agent instructions

## CRITICAL: Contract-first

**NEVER write code without a corresponding YAML contract.** Every `pub` item in this workspace must be bound to at least one contract in `contracts/binding.yaml`. `pmat comply check` enforces coverage; the build fails when an unbound public item exists.

## Verification toolchain by contract category

| Category | Tool | Where |
|---|---|---|
| Behavioural (substitutability, decorator-delegation, adapter-round-trip) | `proptest` | `m*/src/lib.rs` `#[cfg(test)]` |
| Structural (composition-over-inheritance, encapsulation) | `static_analysis` / `code_review` | code review checklist |
| Layout (newtype zero-overhead, session-type zero-overhead) | `static_assertions` | crate body, compile-time |
| Compile-time (object-safety, illegal-transition) | trybuild / `#[deny]` markers | `tests/compile-fail/` |
| Formal | Lean 4 | `lean/OoFromZero/` |

When a contract has `lean_theorem: <name>`, the corresponding Lean proof must be `status: proved`.

## Coverage gate

`cargo llvm-cov --fail-under-lines 100`. There is no "good enough" — 100% line coverage on the workspace is required for CI to pass. `m*/src/main.rs` is excluded; everything else must hit 100%.

## Contract authoring rules

1. New `pub` item → new or extended contract YAML in `contracts/`.
2. Add binding in `contracts/binding.yaml` under the relevant contract.
3. Run `make validate score lint` until clean.
4. Then implement; tests reference the contract by name in a doc comment.
5. `pmat comply refresh-bindings` regenerates `.pmat/binding-index.json`.

## Module conventions

- Each `m<N>-<theme>` crate has `src/lib.rs` (public API, fully covered), optionally `src/main.rs` (demo binary, excluded from coverage).
- Demo binaries print a `contract: <contract-name> holds — OK` line on stderr at exit when their bound contracts pass at runtime.
- Compile-fail tests for object-safety / illegal-transition contracts live in `tests/compile-fail/` using `trybuild` if needed.

## Toolchain pins

- `pv` (aprender-contracts-cli) 0.32+
- `pmat` latest
- Rust 1.75+
- `proptest` 1.x
- `static_assertions` 1.x
- `cargo-llvm-cov` for coverage

## When in doubt

The reference companion repo is `/home/noah/src/wasm-from-zero` (Cargo workspace shape, Makefile, contract YAML format, Lean wiring). The sibling repo is `/home/noah/src/big-o-python-to-rust`. Pattern-match against either before reinventing.
