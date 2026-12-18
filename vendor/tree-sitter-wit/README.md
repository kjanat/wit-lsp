# Vendored WIT grammar

The grammar and queries come from [Michael-F-Bryan/tree-sitter-wit at
`3d0f10f`](https://github.com/Michael-F-Bryan/tree-sitter-wit/tree/3d0f10ffc57875564b7e537b8797d3b4c996235e)
(MIT). This copy keeps the Rust bindings and the generated files needed by
the workspace. The upstream branch lacks support for fallible constructors.

After editing `grammar.js`, run the following from the repository root with
Node.js and tree-sitter-cli 0.22.5 (the upstream version) installed.

```sh
(cd vendor/tree-sitter-wit && tree-sitter generate --no-bindings)
cargo xtask codegen ast
```

The first codegen run reports an error when it updates the Rust wrappers.
Run it again to verify they are up to date. Commit the regenerated files
so building the workspace only requires the usual Rust and C toolchains.
