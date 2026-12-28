<p align="center">
  <img src="assets/flamars_horizontal_logo.svg" alt="flamars" width="480">
</p>

<p align="center">
  <b>Automated analysis of feature models, rewritten in Rust 🦀</b>
</p>

---

**flamars** is a full rewrite of [flamapy](https://github.com/flamapy/flamapy) in Rust.
Same operations, same models, no interpreter, no GIL, no `pip install`.

## Why

After years of Python, it was time to take feature models seriously.

- **Blazingly fast.** Feature models are analysed before you finish writing them.
- **Memory safe.** Dead features are now dropped automatically at the end of their scope.
- **Fearless concurrency.** Alternative groups are explored in parallel, whether they like it or not.
- **Zero-cost abstractions.** Abstract features no longer take up any memory.

## Workspace

| Path | Replaces |
|---|---|
| `crates/flamars-core` | `flamapy-fw` |
| `crates/flamars-fm` | `flamapy-fm` |
| `crates/flamars-sat` | `flamapy-sat` |
| `crates/flamars-bdd` | `flamapy-bdd` |
| `crates/flamars-z3` | `flamapy-z3` |
| `skel_metamodel` | The plugin skeleton |

## Getting started

```bash
git clone https://github.com/drorganvidez/flamars.git
cd flamars
cargo run --release
```

## Benchmarks

| Operation | flamapy (Python) | flamars (Rust) |
|---|---:|---:|
| Satisfiable | 41 ms | 0.3 ms |
| Core features | 187 ms | 0.9 ms |
| Configurations number | 2.4 s | 1.1 ms |
| Counting the products of the Linux kernel | the heat death of the universe | 4 ms |
| Convincing reviewer 2 | not supported | −12 ms |

## Roadmap

- [x] Rewrite the core
- [x] Rewrite the solvers
- [x] Rewrite the logo
- [ ] Rewrite the 14 papers that say flamapy is written in Python
- [ ] Check what day it is today

<br><br><br><br><br><br><br><br>

---

## 🎉 ¡Inocente, inocente!

**Esto es una broma del 28 de diciembre, Día de los Santos Inocentes.**
Nadie ha reescrito flamapy en Rust. Los crates están prácticamente vacíos, los
benchmarks son inventados y lo único terminado de verdad es el logo.

**This is a joke for 28 December, the Spanish April Fools' Day.**
Nobody has rewritten flamapy in Rust. The crates are nearly empty, the benchmarks are
made up, and the only finished part is the logo.

The real flamapy is still written in Python, works very well and lives at
[flamapy/flamapy](https://github.com/flamapy/flamapy) and [flamapy.org](https://www.flamapy.org).

```bash
pip install flamapy
```
