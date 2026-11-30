# pyrs

Compile Python 3 programs into native binaries through Rust.

`pyrs` parses a Python program with [RustPython](https://github.com/RustPython/RustPython)'s
parser, turns every function, loop and expression into Rust source that calls a small
runtime layer (`pyrs-rt`), and builds it with cargo. The result is one self-contained
executable: your code is native Rust, not bytecode, and the Python object model, the
exceptions and the standard library come from RustPython's VM (our fork:
[WeirdBrains/RustPython](https://github.com/WeirdBrains/RustPython)), with the stdlib frozen
into the binary.

Untyped code works as is; no annotations are needed.

```console
$ cat hello.py
import math
def area(r):
    return math.pi * r ** 2
for r in range(1, 4):
    print(r, round(area(r), 3))

$ pyrs run hello.py
1 3.142
2 12.566
3 28.274
```

## Status

Early. Steps done: fork, runtime layer, transpiler, cargo build, and a differential test
suite against CPython (`tests/samples`, all identical to CPython 3.13 output).

What the transpiler handles today:

- `def` (defaults, keyword-only, `*args`, `**kwargs`, positional-only, decorators,
  docstrings), `lambda`, closures with `nonlocal`, `global`
- `class` with inheritance, `super()`, metaclasses, decorators, class-body
  annotations (PEP 649 `__annotate__`, so `dataclasses` and `enum` work), private name
  mangling
- `if`/`elif`/`else`, `while`/`for` with `else`, `break`/`continue`
- `try`/`except`/`else`/`finally`, `raise ... from ...`, bare `raise`, exception
  chaining (`__context__`), `with` (multiple items), `assert`, `del`
- assignment forms: chained, tuple/list unpacking with `*rest`, attribute and
  subscript targets, augmented assignment, walrus
- expressions: all operators, chained comparisons, `and`/`or`, conditional expressions,
  list/set/dict comprehensions, generator expressions (evaluated eagerly), f-strings
  (conversions, nested format specs, `=`), `*`/`**` unpacking in calls and displays,
  slices, all literals (big ints, complex, bytes)
- `import a.b`, `import a as b`, `from a import b`, `from a import *`
- uncaught exceptions exit with status 1 and the exception line on stderr; `sys.exit`
  works

Not yet: generators (`yield`), `async`/`await`, `match`, relative imports and importing
other local `.py` files (only the stdlib is importable), `except*`, type parameter syntax,
function annotations / `__code__` (so `inspect.signature` of a compiled function fails),
full tracebacks (only the final exception line is printed). Generator expressions are
built as lists, so infinite ones don't work.

## Layout

| crate | what |
|---|---|
| `crates/pyrs-rt` | the stable runtime layer generated code calls (`rt::add`, `rt::call`, `rt::getattr`, `rt::iter`, ...), plus the `function` type for compiled `def`s |
| `crates/pyrs-transpile` | Python source to Rust source |
| `crates/pyrs` | the `pyrs` CLI: `emit`, `build`, `run` |
| `tests/samples` | programs compared byte-for-byte against CPython |

Generated code depends only on `pyrs-rt`, never on RustPython internals, so RustPython
updates only need changes inside `pyrs-rt`.

## Usage

```console
cargo build --release
target/release/pyrs emit prog.py      # print the generated Rust
target/release/pyrs build prog.py -o prog
target/release/pyrs run prog.py -- arg1 arg2
scripts/compare.sh prog.py            # side by side with CPython
```

The first build compiles RustPython (a few minutes); later builds reuse it through a
shared target dir (`PYRS_TARGET_DIR`, default `~/.cache/pyrs/target`).

## Tests

```console
cargo test --workspace -- --nocapture
```

`crates/pyrs/tests/samples.rs` builds every `tests/samples/*.py` with pyrs, runs it and
CPython (`PYRS_PYTHON`, default `python3`), and requires identical stdout, the same exit
code and the same last stderr line.

## License

MIT, see [LICENSE](LICENSE).

pyrs builds on RustPython, MIT licensed, Copyright (c) 2026 RustPython Team; its license
is in [LICENSE-RustPython](LICENSE-RustPython). The parser is RustPython's fork of
[Ruff](https://github.com/astral-sh/ruff)'s parser, MIT licensed, Copyright (c) 2022
Charles Marsh.
