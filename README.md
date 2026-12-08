# Stepsweeper

A Minesweeper-style game with hidden villages, and the first game made with the
[Isomancy engine](https://github.com/isomancy-project/isomancy). It also shows
how to build a game on the engine. See the [PRD](docs/PRD.md) for its goals and
rules.

## Run

The game uses the engine by its path, so the `isomancy` and `sample`
repositories must be next to each other:

```text
isomancy-project/
├── isomancy/
└── sample/
```

Then, in `sample`:

```bash
cargo run
```

`isomancy doctor` checks the game and the tools it needs. How to install Rust
and the `isomancy` command is explained in the engine's
[README](https://github.com/isomancy-project/isomancy#setup).

## Setup

`setup/` holds this game's copy of `isomancy-setup`. It defines values that the
engine is built with, such as the world space. The `[patch]` section in
`Cargo.toml` makes the engine use this copy instead of its own, so the game can
change these values without changing the engine.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
