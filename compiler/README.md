# Zyron compiler MVP

Early Rust CLI compiler. Current supported statements: string/number/boolean variable assignments and `p,` printing of strings or variables. Targets: Rust, C++, Python. Conditionals, loops, functions, and aliases are specified as proposals and are not yet implemented.

Build with `cargo build --release`. Usage: `zyron build examples/hello.zy --target python -o hello.py`.
