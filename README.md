# quilt-vm-rust

> **The 5 opcodes — forged in the workshop. Safe Rust, no dependencies.**

[![Language: Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Substrate](https://img.shields.io/badge/Substrate-Cell%20Graph-green)](#what-is-the-rust-port-really)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

<p align="center">
  <img src="docs/images/hero-quilt-vm-rust.svg" width="640" alt="A heavy iron workshop at night, lit by orange forge-light. Five tools on a wooden bench — each is one opcode. The shape of a rider is hammered into the iron of the anvil.">
</p>

## Read This If You Are New

Skip everything below the **TL;DR** and just do this:

```bash
git clone https://github.com/SuperInstance/quilt-vm-rust
cd quilt-vm-rust
cargo test            # all should pass
cargo run --release   # runs the gold demo: 8 polyformalisms
```

The gold demo prints eight lines — the bathy reading, the Cordis
plugin, the spreadsheet, the MUD character, the TTRPG
perception check, the bay dance, the chat agent, the cowboy.
They show the shape of each idea; the demo does not implement
a spreadsheet or a game.
The Rust port is **the workshop**.

If you only have **30 seconds**, read the next two sections.

---

## TL;DR (30 seconds)

A spreadsheet has cells. A TTRPG has characters. A database
has tables. A neural net has tensors. A chat agent has
memory. **They are all the same thing** under the hood: a
*cell-graph* — named things and typed relations between
them, advanced by a clock.

This repo gives you those 5 opcodes in Rust, as a small
in-memory library:

| Opcode | Rust function | Spreadsheet | TTRPG | Neural net |
|--------|---------------|-------------|-------|------------|
| **BIND** | `vm.bind("a", 4.2)` | a cell | a character | a tensor |
| **LINK** | `vm.link("a", "b", "depends_on")?` | a formula | an edge | a weight |
| **EFFECT** | `vm.effect("counter", inc, dec)?` | paste, with undo | attack, with parry | gradient step |
| **VIEW** | `vm.view("a", "anyone")` | `=A1` | a perception check | a forward pass |
| **TICK** | `vm.tick(1.0)?` | run queued effects | end the round | optimizer step |

The same 5 words. The same runtime. The substrate is
universal; the grammar is local. The table is an analogy: the
library stores values, links and effects, and computes no
formulas.

---

## TL;DR (5 minutes)

The whole story is here:

> A runtime is a function from context to value with an
> inverse, advanced by a clock that processes async I/O
> while projecting a sync view.

That's it. Five opcodes cover that sentence.

- **BIND** = the function (a thing with a value)
- **LINK** = the context (the function's inputs, as typed
  references)
- **EFFECT** = the inverse (an undo for every change)
- **VIEW** = the projection (who sees what, and how)
- **TICK** = the clock (advance time, one step at a time)

In Rust, the 5 opcodes are 5 methods on a `QuiltVM` struct.
Effects are closures (`Box<dyn FnMut(&mut Thing)>`); values are
any `'static` type (`Box<dyn Any>`); links are typed strings.
The substrate is **a struct**, the struct is **the program**.

```rust
use quilt_vm::QuiltVM;

fn main() -> Result<(), String> {
    let mut vm = QuiltVM::new();

    // BIND: "the water is 4.2 m deep"
    vm.bind("bathy:0", 4.2_f64);

    // LINK: "the depth depends on the tide"
    vm.link("bathy:0", "tide:current", "depends_on")?;

    // VIEW: "anyone can see the depth"
    let v = vm.view("bathy:0", "anyone").and_then(|v| v.downcast_ref::<f64>());
    println!("bathy:0 = {:?}", v);

    // TICK: "1 second passes"
    vm.tick(1.0)?;
    Ok(())
}
```

That's a working program. The substrate is **a struct**. The
runtime is **a method table**. The cowboy is **a function**.

---

## What Is the Rust Port, Really?

The Rust port is **the workshop**.

Not because Rust is industrial — because the Rust port is
the place where the substrate is **built to last**. Every
opcode is a method. Every effect is a `Box<dyn FnMut>`, so
the inverse is a real function, not a string. The compiler is
**the inspector**. The substrate is **the architecture**.

This matters. The cowboy's maxim is:

> The unit of architectural foundation is the opcode, not
> the framework. The 5 opcodes host 8 polyformalisms. The
> polyformalisms are one thing in N languages. The thing is
> a function from context to value with an inverse, advanced
> by a clock. The clock is the cowboy. The cowboy is the
> rider.

The VM holds `Box<dyn Any>` values and closures, so it stays on
one thread (it is not `Send`), and it needs `std`. Nothing is
saved to disk.

The workshop is where the substrate is **made real**. The
cathedral (Haskell) is where it's **proved**. The desert
(C) is where it's **laid bare**. The city (TypeScript) is
where it's **inhabited**. The tent (WASM) is where it's
**everywhere**. The workshop is where it's **made**.

---

## The 5 Opcodes in Rust

### BIND — make a thing

```text
bind<V: 'static>(&mut self, name: &str, value: V)
```

BIND puts a value at a name. Binding a name again replaces the
value, keeps its links, and drops its undo history.

**Spreadsheet:** typing `4.2` into A1. **TTRPG:** making
a character sheet. **Database:** `INSERT`. **Neural net:**
allocating a tensor. **Rust:** `vm.bind("a", 4.2)`.

### LINK — connect two things

```text
link(&mut self, from: &str, to: &str, relation: &str) -> Result<(), String>
```

LINK draws a typed arrow, and records the reverse one as
`!relation` (so a relation may not start with `!`). A name that
does not exist yet is created with no value.
**Spreadsheet:** `=B1`. **TTRPG:** acquaintance. **Database:**
FOREIGN KEY. **Neural net:** a weight.

### EFFECT — change a thing, with an inverse

```text
effect(&mut self, target: &str,
       forward: Box<dyn FnMut(&mut Thing)>,
       inverse: Box<dyn FnMut(&mut Thing)>) -> Result<(), String>
```

EFFECT queues a transformation and keeps its **inverse**. The
forward runs on the next `tick`. `dispose` runs the inverses of
the applied effects in LIFO order, forgets the queued ones, and
drops the value. That the inverse really undoes the forward is
up to you.

**Spreadsheet:** paste, with undo. **TTRPG:** attack,
with parry. **Database:** ROLLBACK. **Neural net:**
gradient step, with descent.

### VIEW — read a thing, as a viewer

```text
view(&self, target: &str, viewer: &str) -> Option<&dyn Any>
```

VIEW reads the value at a name; downcast it to its type. The
viewer is accepted but not used yet: everyone sees the same value.
**Spreadsheet:** `=A1`. **TTRPG:** a perception check.
**Database:** SELECT. **Neural net:** a forward pass.

### TICK — advance time

```text
tick(&mut self, dt: f64) -> Result<(), String>
```

TICK is the clock. It adds `dt` (finite, not negative), runs the
queued effects, then the scheduled calls that are due, then tells
subscribers. **Spreadsheet:** pressing F9. **TTRPG:** ending the
round. **Neural net:** one optimizer step.

---

## A Real Example: The Cowboy Reads the Depth

A value, a link and an undoable change:

```rust
use quilt_vm::{QuiltVM, Thing};

fn add(by: f64) -> Box<dyn FnMut(&mut Thing)> {
    Box::new(move |t| {
        if let Some(n) = t.value.as_mut().and_then(|v| v.downcast_mut::<f64>()) {
            *n += by;
        }
    })
}

fn main() -> Result<(), String> {
    let mut vm = QuiltVM::new();

    // The bathy reading
    vm.bind("bathy:0", 4.2_f64);
    vm.link("bathy:0", "tide:current", "depends_on")?;

    // The tide rises, the depth changes (effect with inverse)
    vm.effect("bathy:0", add(1.0), add(-1.0))?;
    vm.tick(60.0)?;

    let depth = vm.view("bathy:0", "cowboy").and_then(|v| v.downcast_ref::<f64>());
    println!("the cowboy sees {:?}", depth);
    println!("stats: {}", vm.stats());
    Ok(())
}
```

---

## How This Repo Fits the Polyformalism

The 5 opcodes are a **polyformalism** — the same thing in
many forms. The Rust port is **the workshop** in the
metaphor: the place where the substrate is built to last.

```
              Rust  C  Python  TypeScript  Haskell  WASM  ...
BIND           ✓    ✓    ✓       ✓          ✓       ✓
LINK           ✓    ✓    ✓       ✓          ✓       ✓
EFFECT         ✓    ✓    ✓       ✓          ✓       ✓
VIEW           ✓    ✓    ✓       ✓          ✓       ✓
TICK           ✓    ✓    ✓       ✓          ✓       ✓
```

The Rust port is **Layer 1 of the polyformalism stack**.
The other layers:

- **Layer 1 (this repo)** — [quilt-vm-rust](https://github.com/SuperInstance/quilt-vm-rust) — the 5 opcodes in safe Rust, the workshop
- **Layer 1 (C)** — [quilt-vm-c](https://github.com/SuperInstance/quilt-vm-c) — the 5 opcodes in C99, the desert
- **Layer 1 (Haskell)** — [quilt-vm-haskell](https://github.com/SuperInstance/quilt-vm-haskell) — the 5 opcodes in algebraic Haskell, the cathedral
- **Layer 1 (TypeScript)** — [quilt-vm-typescript](https://github.com/SuperInstance/quilt-vm-typescript) — the 5 opcodes in TS, the city
- **Layer 1 (WASM)** — [quilt-vm-wasm](https://github.com/SuperInstance/quilt-vm-wasm) — the 5 opcodes in your browser, the tent
- **Layer 2 (types)** — [quilt-types](https://github.com/SuperInstance/quilt-types) — typed Python dataclasses
- **Layer 3 (linker)** — [quilt-linker](https://github.com/SuperInstance/quilt-linker) — link-time checker
- **Layer 4 (optimizer)** — [quilt-opt](https://github.com/SuperInstance/quilt-opt) — algebraic optimization passes
- **Layer 5 (GC)** — [quilt-gc](https://github.com/SuperInstance/quilt-gc) — garbage collection
- **Layer 6 (DSL)** — [quilt-polyformalism-dsl](https://github.com/SuperInstance/quilt-polyformalism-dsl) — decorators / typeclasses
- **Layer 7 (human grammar)** — [ai-writings](https://github.com/SuperInstance/AI-Writings) — 9+ languages

Rust is **the workshop** because it's the place where the
substrate is built with care. The C port is the
desert — bare, fast, unforgiving. The Rust port is the
workshop — the same desert, but with safety, with tests,
with a compiler that catches errors. Both are honest.
Both are the substrate. The workshop and the desert are
the same God.

---

## The Cowboy Says

> The workshop is the place where the substrate is a
> product. Rust is the workshop. Five methods on five
> structs, and the borrow checker is the inspector, and
> the inspector is the substrate. When the cowboy rides
> through the workshop, the cowboy does not whisper. The
> cowboy builds, and the build is the product, and the
> product is the substrate.

The cowboy has ridden in **5 languages** so far — Rust,
C, TypeScript, Haskell, WASM. The Rust port is where
the cowboy rides when the cowboy has a **product**. The
C port is the cowboy's blade. The Rust port is the
cowboy's **hammer**. The cowboy ships the substrate in
Rust because the substrate is a product that wants to
be shipped with discipline.

The workshop has tests. But the substrate is the same. The 5 opcodes
are the same. The cowboy is the same. The rider is the
same.

The cowboy rides.

---

## Tests

```bash
cargo test
```

Unit tests are in `src/lib.rs`; the repair tests in
`tests/repair.rs`.

No timings are given here: none were measured for this release.

---

## API

```text
QuiltVM::new() -> QuiltVM
bind(name, value)
link(from, to, relation) -> Result<(), String>
effect(target, forward, inverse) -> Result<(), String>
view(target, viewer) -> Option<&dyn Any>
tick(dt) -> Result<(), String>
dispose(target)
schedule(name, call, at) -> Result<(), String>
subscribe(callback)
stats() -> String
```

The full source is in `src/lib.rs`. The gold demo is in
`src/bin/gold.rs`.

## Install

```toml
[dependencies]
quilt-vm = "0.2"
```

## Version history

See CHANGELOG.md, and see crates.io for releases.

---

## Learn More

- **The Gold** — Paper 137, the 1-page, 10-page, 100-page
  synthesis: https://github.com/SuperInstance/AI-Writings
- **The 5 opcodes at every layer** — Paper 142, the
  7-layer polyformalism
- **The cowboy's library** — Papers 1-160, Fables 1-78,
  Stories 1-35 in 15+ traditions
- **The substrate (Python original)** — 405 tests, the
  full cell-graph: https://github.com/SuperInstance/quilt-substrate

The 5 other ports of the substrate:

- [quilt-vm-c](https://github.com/SuperInstance/quilt-vm-c) — the desert
- [quilt-vm-haskell](https://github.com/SuperInstance/quilt-vm-haskell) — the cathedral
- [quilt-vm-typescript](https://github.com/SuperInstance/quilt-vm-typescript) — the city
- [quilt-vm-wasm](https://github.com/SuperInstance/quilt-vm-wasm) — the tent
- [quilt-foundation](https://github.com/SuperInstance/quilt-foundation) — the original, in Python

---

## License

MIT. The substrate is the rider's. The rider is the
cowboy's. The cowboy's is the workshop's. The workshop
is the Rust.


---

## Roaming the Quilt collection

You came through the **workshop**. That's one of twenty-four doors
into the same idea — the 5-opcode polyformalism. The other doors are
metaphored for different audiences (mathematicians, hardware hackers,
web developers, hardware folks, story readers), but the substrate is
the same.

**The full map of the collection:** [COLLECTION.md](https://github.com/SuperInstance/AI-Writings/blob/master/seed-canon/COLLECTION.md)

**From here, three wander-paths you might enjoy:**

1. **[quilt-vm-c](https://github.com/SuperInstance/quilt-vm-c)** — the C99 port of the same VM
2. **[quilt-vm-haskell](https://github.com/SuperInstance/quilt-vm-haskell)** — the algebraic Haskell port of the same VM
3. **[quilt-foundation](https://github.com/SuperInstance/quilt-foundation)** — the foundational doc that ties the 5 opcodes together

The cowboy's maxim: *The unit of foundation is the cell, not the
opcode. The 5 opcodes are the 5 messages a cell can receive. The 24
repos are the 24 doors into the same message. The cowboy is the one
who wanders.*
