# Changelog

## [0.2.0](https://github.com/kjanat/wit-lsp/compare/wit-syntax-v0.1.0...wit-syntax-v0.2.0) (2026-12-21)


### Features

* native ARM64 release assets ([#28](https://github.com/kjanat/wit-lsp/issues/28)) ([83decef](https://github.com/kjanat/wit-lsp/commit/83decef90f9ee1017edccc33d845bda813e67117))

## 0.1.0 (2026-12-20)

### ⚠ BREAKING CHANGES

- Switched over to a different version of `tree-sitter-wit`

### Features

- Extracted the strongly-typed AST nodes from `wit_compiler::ast` into its own crate ([012a2bf](https://github.com/kjanat/wit-lsp/commit/012a2bfea42c5e3e2e33892d9b804eba3a1590ed))
- Switched over to a different version of `tree-sitter-wit` ([c97da9f](https://github.com/kjanat/wit-lsp/commit/c97da9fad65a76c22a6221812f4b128926d40143))

### Bug Fixes

- **parser:** use Bytecode Alliance’s WIT grammar for fallible constructors ([#2](https://github.com/kjanat/wit-lsp/issues/2)) ([0a0cc05](https://github.com/kjanat/wit-lsp/commit/0a0cc05117b018ec26cf495fd38d1fe1810a83c5))
