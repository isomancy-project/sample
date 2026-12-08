# Stepsweeper

A Minesweeper-style game with hidden villages, and the first game made with the
[Isomancy engine](https://github.com/isomancy-project/isomancy). It also shows
how to build a game on the engine. See the [PRD](docs/PRD.md) for its goals and
rules.

## Run

```bash
cargo run
```

Cargo downloads the engine release that [Cargo.toml](Cargo.toml) names by its
tag.

`isomancy doctor` checks the game and the tools it needs. How to install Rust
and the `isomancy` command is explained in the engine's
[README](https://github.com/isomancy-project/isomancy#setup).

### Using a local engine

To try engine changes that are not released yet, clone the engine next to this
repository and add this to [Cargo.toml](Cargo.toml):

```toml
[patch."https://github.com/isomancy-project/isomancy"]
isomancy = { path = "../isomancy" }
```

Do not commit it, or the changes it makes to `Cargo.lock`.

## Setup

`setup/` holds this game's copy of `isomancy-setup`. It defines values that the
engine is built with, such as the world space. The `[patch]` section in
`Cargo.toml` makes the engine use this copy instead of its own, so the game can
change these values without changing the engine.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
