# Zyron Language Specification

**Status:** Early design / MVP specification  
**Source extension:** `.zy`  
**Project:** AIRCIMPco

## 1. Vision

Zyron is a beginner-friendly programming language designed around readable, compact commands. One Zyron source file should be translatable into source code for multiple backends:

- Rust
- C++
- Python

This is source-to-source compilation. Rust and C++ output can subsequently be compiled by their respective toolchains; Python output runs with Python. Zyron itself does not currently emit native machine code.

## 2. Design principles

- Simple syntax for first-time programmers.
- Consistent behavior across backends.
- Helpful, readable diagnostics.
- Small core language before advanced features.
- Explicitly documented syntax and compatibility.

## 3. Source files and encoding

- Extension: `.zy`
- Encoding: UTF-8
- One statement per line in the initial language profile.
- Blank lines are ignored.
- Comments and multiline blocks will be standardized in a later revision.

## 4. Core syntax proposals

The examples below record the language design agreed so far. Items marked **provisional** require implementation tests before being treated as stable.

### 4.1 Print

```zy
p, "Hello, World!"
```

Prints the supplied value followed by a newline.

A variable can be printed by name:

```zy
name= "Mahmud"
p,name
```

### 4.2 Variables

```zy
name= "Mahmud"
age= 13
p,name
```

Assignment uses an identifier, equals sign, and expression. Initial types: string, integer, decimal, and boolean. Type inference and reassignment rules must be enforced consistently by every backend.

### 4.3 Conditional statements

```zy
if, age >= 13, p/ "teenager"
else, p/ "Not yet"
```

The intended meaning is: evaluate the condition and execute the matching output branch. The compact one-line branch form is provisional. The canonical comparison operator is `>=`; whitespace inside the operator is not significant in the proposed grammar.

### 4.4 Repeat loop

```zy
(r)5-p/ "Zyron"
```

Intended meaning: repeat the print operation five times. The exact grammar for loop bodies, nesting, and loop variables remains provisional.

### 4.5 Callable aliases

```zy
@f.to.cn

@Print = mah
@Loop = bah
mah./bah (yt-5)
```

The intended feature is custom callable names for built-in functions. The agreed scope is **both**:
- Global built-in aliases, available across projects when configured.
- Project-specific aliases, scoped to one project.

The precise invocation grammar, alias persistence format, collision behavior, and alias chaining are not yet finalized. Do not guess these semantics.

### 4.6 Functions

Function syntax is still under design. A previous sketch was:

```zy
f. greet (name)=n.
p/ "Hello" + n.
n./ Mahmud
```

This is an idea, not a stable grammar. Do not rely on it in production examples until the function design is approved.

## 5. Types and expressions

Planned initial values:
- String literals using double quotes.
- Integers.
- Decimal numbers.
- Boolean values.

Planned operators:
- Arithmetic: `+`, `-`, `*`, `/`
- Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`
- Logical operators: to be specified.

Operator precedence, string interpolation, null values, collections, and type conversion remain open design areas.

## 6. Compiler architecture

The intended compiler pipeline:

1. Read UTF-8 `.zy` source.
2. Lexical analysis (tokens).
3. Parsing (syntax tree).
4. Semantic validation (names, types, scopes).
5. Backend code generation.
6. Optional invocation of the selected target toolchain.

Backend selection:
- `rust`
- `cpp`
- `python`

The compiler must not claim that successful source generation proves the generated program compiles or runs. Those are separate validation stages.

## 7. Diagnostics

Diagnostics should include:
- File name.
- Line and column where available.
- Short description of the issue.
- Suggested correction when safe and unambiguous.

## 8. Compatibility and stability

Until a feature has parser tests and backend tests, label it experimental. A syntax change requires updating:
- This specification.
- README examples.
- AI skill instructions.
- Compiler tests.
- Website documentation.

## 9. Open design decisions

- Final whitespace and statement termination rules.
- Comment syntax.
- Canonical conditional block syntax and nesting.
- Loop body syntax and loop variables.
- Function declaration, parameters, return values, and calls.
- Alias declaration/invocation grammar and persistence.
- Type conversion and type checking.
- Standard library and package model.
