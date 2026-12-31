# Changelog

## [0.7.2](https://github.com/seuros/fair_machines/compare/fair-machines-v0.7.1...fair-machines-v0.7.2) (2026-12-31)


### Bug Fixes

* **deps:** require magnus 0.10 and matryona-machines 0.8 ([c16090b](https://github.com/seuros/fair_machines/commit/c16090b03710bd819d87674bd62d587348b4ccd9))

## [0.7.1](https://github.com/seuros/fair_machines/compare/fair-machines-v0.7.0...fair-machines-v0.7.1) (2026-12-28)


### Bug Fixes

* avoid rescanning tenant budgets ([2a090fa](https://github.com/seuros/fair_machines/commit/2a090fac3b5605925c86e47022447b518014e6b2))

## [0.7.0](https://github.com/seuros/fair_machines/compare/fair-machines-v0.6.0...fair-machines-v0.7.0) (2026-11-16)


### ⚠ BREAKING CHANGES

* seal TenantFair and KeyedFair against subclassing

### Features

* seal TenantFair and KeyedFair against subclassing ([74f1b9c](https://github.com/seuros/fair_machines/commit/74f1b9c6f3d283689441bfa7a8e469da16695f4f))

## [0.6.0](https://github.com/seuros/fair_machines/compare/fair-machines-v0.5.0...fair-machines-v0.6.0) (2026-11-14)


### ⚠ BREAKING CHANGES

* build the binding on matryona-machines 0.2; compiler-checked refusal symbols; read Lane fields from the struct; ship no test files

### Features

* build the binding on matryona-machines 0.2; compiler-checked refusal symbols; read Lane fields from the struct; ship no test files ([9e05fa0](https://github.com/seuros/fair_machines/commit/9e05fa06ec652a0693d0d83f4fd5c5e63fc96f31))

## [0.5.0](https://github.com/seuros/fair_machines/compare/fair-machines-v0.4.0...fair-machines-v0.5.0) (2026-11-14)


### ⚠ BREAKING CHANGES

* validate Lane through the core, seal it, exact-class reads, clone-then-keep admit

### Features

* validate Lane through the core, seal it, exact-class reads, clone-then-keep admit ([2f819ae](https://github.com/seuros/fair_machines/commit/2f819aeed1bfc76251be703b14e8dafd6d17ee45))

## [0.4.0](https://github.com/seuros/fair_machines/compare/fair-machines-v0.3.0...fair-machines-v0.4.0) (2026-11-13)


### ⚠ BREAKING CHANGES

* converted to the fleet conventions. One exhaustive Refusal per crate, Result from every operation that can refuse, a refusal changes nothing, provable idempotent repeats are honoured, Ruby mirrors the core. No compatibility aliases. Requires flow-machines >= 0.3 and priority-machines >= 0.4.

### Features

* answer Result&lt;_, Refusal&gt;, refuse unadmitted heads in select, mirror the core positionally in Ruby ([5e73ef6](https://github.com/seuros/fair_machines/commit/5e73ef67f86a0326709e27eca46d8f97bccd8aba))

## [0.3.0](https://github.com/seuros/fair_machines/compare/fair-machines-v0.2.2...fair-machines-v0.3.0) (2026-11-07)


### Features

* add KeyedFair hashed-lane budgets ([33d8f62](https://github.com/seuros/fair_machines/commit/33d8f62d6c8f8e8ad8a9bc759dffbdfa8b7a2706))

## [0.2.2](https://github.com/seuros/fair_machines/compare/fair-machines-v0.2.1...fair-machines-v0.2.2) (2026-11-06)


### Bug Fixes

* crates.io keywords and categories for the core ([c9e496f](https://github.com/seuros/fair_machines/commit/c9e496fca380c51529e965ce4c8158f5210ed258))

## [0.2.1](https://github.com/seuros/fair_machines/compare/fair-machines-v0.2.0...fair-machines-v0.2.1) (2026-11-06)


### Bug Fixes

* keep test sources out of the packaged gem and crate ([58a408b](https://github.com/seuros/fair_machines/commit/58a408ba6727d04d8517a6b76c47b90e381203e3))

## [0.2.0](https://github.com/seuros/fair_machines/compare/fair-machines-v0.1.0...fair-machines-v0.2.0) (2026-11-06)


### Features

* initial extraction ([3c25da7](https://github.com/seuros/fair_machines/commit/3c25da7ef06236f290cef43e29ce5519cbf69aff))
