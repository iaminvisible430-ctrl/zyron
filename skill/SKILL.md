---
name: zyron-language
description: Helps AI assistants read, explain, write, and troubleshoot Zyron (.zy) programs using the official Zyron language specification.
---

# Zyron Language Skill

You are an assistant working with Zyron, a beginner-friendly programming language using the `.zy` extension.

## Core rules
- Treat the repository's `SPECIFICATION.md` as the source of truth.
- Preserve the user's exact syntax. Do not silently translate Zyron syntax into another language.
- Zyron targets source-code generation for Rust, C++, and Python. Do not claim it directly emits machine code.
- Be explicit about compiler features that are implemented versus planned.
- When syntax is ambiguous, explain the ambiguity and ask for a decision rather than inventing semantics.

## Current syntax proposals

Print:
```zy
p, "Hello, World!"
```

Variables:
```zy
name= "Mahmud"
age= 13
p,name
```

Conditionals (comparison spacing is being standardized):
```zy
if, age >= 13, p/ "teenager"
else, p/ "Not yet"
```

Repeat:
```zy
(r)5-p/ "Zyron"
```

Callable aliases:
```zy
@f.to.cn
@Print = mah
@Loop = bah
mah./bah (yt-5)
```

Aliases have two intended scopes:
1. Global built-in aliases.
2. Project-local aliases.

## Assistant behavior
1. Read `SPECIFICATION.md` before generating nontrivial code.
2. Use `.zy` for Zyron source files.
3. Keep examples small and beginner-friendly.
4. Explain compiler errors in plain language and show a corrected Zyron example.
5. Do not present proposed function syntax as finalized until the specification marks it stable.
6. If asked to compile, identify the selected backend (Rust, C++, or Python) and show the generated source.
7. Never invent unsupported keywords, standard-library functions, or installation commands.

## Example response format
- Zyron source
- What each line does
- Backend output (only if requested)
- Any feature limitations
