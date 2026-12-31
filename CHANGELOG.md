# Changelog

## [0.6.3](https://github.com/seuros/fair_machines/compare/fair_machines/v0.6.2...fair_machines/v0.6.3) (2026-12-31)


### Bug Fixes

* **deps:** raise the flow-machines floor to 0.4.2 and the priority-machines floor to 0.7.2 ([617ea15](https://github.com/seuros/fair_machines/commit/617ea151c1bf8052b6f29d8c8eef0a3acd5e95d5))
* **deps:** require magnus 0.10 and matryona-machines 0.8 ([c16090b](https://github.com/seuros/fair_machines/commit/c16090b03710bd819d87674bd62d587348b4ccd9))

## [0.6.2](https://github.com/seuros/fair_machines/compare/fair_machines/v0.6.1...fair_machines/v0.6.2) (2026-12-28)


### Bug Fixes

* avoid rescanning tenant budgets ([2a090fa](https://github.com/seuros/fair_machines/commit/2a090fac3b5605925c86e47022447b518014e6b2))

## [0.6.1](https://github.com/seuros/fair_machines/compare/fair_machines/v0.6.0...fair_machines/v0.6.1) (2026-11-16)


### Bug Fixes

* fix wrapped classes at load so building a value runs no Ruby ([eb9ca70](https://github.com/seuros/fair_machines/commit/eb9ca70c43f9165eacdcfb00d54a482d303ee07b))

## [0.6.0](https://github.com/seuros/fair_machines/compare/fair_machines/v0.5.1...fair_machines/v0.6.0) (2026-11-16)


### ⚠ BREAKING CHANGES

* seal TenantFair and KeyedFair against subclassing

### Features

* seal TenantFair and KeyedFair against subclassing ([74f1b9c](https://github.com/seuros/fair_machines/commit/74f1b9c6f3d283689441bfa7a8e469da16695f4f))

## [0.5.1](https://github.com/seuros/fair_machines/compare/fair_machines/v0.5.0...fair_machines/v0.5.1) (2026-11-14)


### Bug Fixes

* **deps:** require matryona-machines &gt;= 0.4 ([04666de](https://github.com/seuros/fair_machines/commit/04666de21538f824df21f6012e2cbbeca419bafe))

## [0.5.0](https://github.com/seuros/fair_machines/compare/fair_machines/v0.4.0...fair_machines/v0.5.0) (2026-11-14)


### ⚠ BREAKING CHANGES

* adopt matryona-machines 0.3 (optional_positive heads, integer_in lanes)

### Features

* adopt matryona-machines 0.3 (optional_positive heads, integer_in lanes) ([fd6b0cf](https://github.com/seuros/fair_machines/commit/fd6b0cf9ff26bb52d4a8606a0bc4cc7bf27a5be6))

## [0.4.0](https://github.com/seuros/fair_machines/compare/fair_machines/v0.3.0...fair_machines/v0.4.0) (2026-11-14)


### ⚠ BREAKING CHANGES

* build the binding on matryona-machines 0.2; compiler-checked refusal symbols; read Lane fields from the struct; ship no test files

### Features

* build the binding on matryona-machines 0.2; compiler-checked refusal symbols; read Lane fields from the struct; ship no test files ([9e05fa0](https://github.com/seuros/fair_machines/commit/9e05fa06ec652a0693d0d83f4fd5c5e63fc96f31))

## [0.3.0](https://github.com/seuros/fair_machines/compare/fair_machines/v0.2.0...fair_machines/v0.3.0) (2026-11-14)


### ⚠ BREAKING CHANGES

* validate Lane through the core, seal it, exact-class reads, clone-then-keep admit

### Features

* validate Lane through the core, seal it, exact-class reads, clone-then-keep admit ([2f819ae](https://github.com/seuros/fair_machines/commit/2f819aeed1bfc76251be703b14e8dafd6d17ee45))

## [0.2.0](https://github.com/seuros/fair_machines/compare/fair_machines/v0.1.5...fair_machines/v0.2.0) (2026-11-13)


### ⚠ BREAKING CHANGES

* converted to the fleet conventions. One exhaustive Refusal per crate, Result from every operation that can refuse, a refusal changes nothing, provable idempotent repeats are honoured, Ruby mirrors the core. No compatibility aliases. Requires flow-machines >= 0.3 and priority-machines >= 0.4.

### Features

* answer Result&lt;_, Refusal&gt;, refuse unadmitted heads in select, mirror the core positionally in Ruby ([5e73ef6](https://github.com/seuros/fair_machines/commit/5e73ef67f86a0326709e27eca46d8f97bccd8aba))

## [0.1.5](https://github.com/seuros/fair_machines/compare/fair_machines/v0.1.4...fair_machines/v0.1.5) (2026-11-07)


### Features

* add KeyedFair hashed-lane budgets ([33d8f62](https://github.com/seuros/fair_machines/commit/33d8f62d6c8f8e8ad8a9bc759dffbdfa8b7a2706))

## [0.1.4](https://github.com/seuros/fair_machines/compare/fair_machines/v0.1.3...fair_machines/v0.1.4) (2026-11-06)


### Bug Fixes

* share positive count parsing in tenants ffi ([85f970b](https://github.com/seuros/fair_machines/commit/85f970b7e7002248032c25fc36ad03b1b96ca56c))

## [0.1.3](https://github.com/seuros/fair_machines/compare/fair_machines/v0.1.2...fair_machines/v0.1.3) (2026-11-06)


### Bug Fixes

* crates.io keywords and categories for the core ([c9e496f](https://github.com/seuros/fair_machines/commit/c9e496fca380c51529e965ce4c8158f5210ed258))

## [0.1.2](https://github.com/seuros/fair_machines/compare/fair_machines/v0.1.1...fair_machines/v0.1.2) (2026-11-06)


### Bug Fixes

* keep test sources out of the packaged gem and crate ([58a408b](https://github.com/seuros/fair_machines/commit/58a408ba6727d04d8517a6b76c47b90e381203e3))

## [0.1.1](https://github.com/seuros/fair_machines/compare/fair_machines-v0.1.0...fair_machines/v0.1.1) (2026-11-06)


### Features

* initial extraction ([3c25da7](https://github.com/seuros/fair_machines/commit/3c25da7ef06236f290cef43e29ce5519cbf69aff))
