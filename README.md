# Zyron

**A small, readable language with multiple code-generation targets.**

Zyron uses `.zy` source files and is being designed to translate one program into Rust, C++, or Python source code.

> **Development status:** Early development. The syntax and compiler are evolving. See [SPECIFICATION.md](SPECIFICATION.md) for stable versus provisional features.

## Vision

Write a simple program once, then generate source code for a target backend:

| Backend | Output |
| --- | --- |
| Rust | Rust source |
| C++ | C++ source |
| Python | Python source |

Zyron is a source-to-source compiler project. It does not currently generate machine code directly.

## Example

```zy
p, "Hello, World!"

name= "Mahmud"
age= 13
p,name

if, age >= 13, p/ "teenager"
else, p/ "Not yet"
```

Provisional repeat syntax:

```zy
(r)5-p/ "Zyron"
```

## Planned compiler workflow

```text
program.zy
   |
Lexer -> Parser -> Semantic checks
   |
Rust | C++ | Python code generator
   |
generated source files
```

## Repository layout

- `SPECIFICATION.md` — language design and syntax status.
- `examples/` — sample Zyron programs.
- `skill/SKILL.md` — instructions for AI assistants.
- `compiler/` — compiler implementation (being developed).
- `website/` — installation and documentation site (being developed).

## Installation

The compiler and downloadable release packages are not ready yet. Do not run unofficial installation scripts. Follow this repository for release announcements.

## AI assistant support

The official assistant skill is at [skill/SKILL.md](skill/SKILL.md). It teaches assistants to follow the specification, preserve syntax, and distinguish implemented features from proposals.

## Contributing

Issues and discussions are welcome. Before proposing syntax changes, check the open design decisions in [SPECIFICATION.md](SPECIFICATION.md).

## License

Zyron is distributed under the MIT License. See [LICENSE](LICENSE).

---

Created by AIRCIMPco.
