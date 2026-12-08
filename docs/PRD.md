# Stepsweeper - Product Requirements Document

**Status:** Approved · **Author:** Joel Hirsbrunner · **Date:** 2026-12-08

## 1. Summary

Stepsweeper is the first game made with the [Isomancy
engine](https://github.com/isomancy-project/isomancy). In a hex-grid
minefield, the player uncovers tiles by walking on them, with smooth movement
and jumps. They also find a hidden village and bring collectibles to its NPCs.
There are five small levels. Minefields are generated, while the villages and
NPCs are made by hand.

The crate and repository are named `sample`.

## 2. Problem statement

The engine is built for the games that use it: each game decides what the next
engine version needs (see the engine's
[summary](https://github.com/isomancy-project/isomancy/blob/master/docs/PRD.md#1-summary)).
Without a real game, its features would have nothing to drive them or prove
that they work together. Other developers would also have no complete project
to learn from. Stepsweeper is that game: small enough to finish, but it still
needs every v1 subsystem.

## 3. Goals and success metrics

- **Drive and prove the engine** → The game meets the engine's [v1 game
  goal](https://github.com/isomancy-project/isomancy/blob/master/docs/PRD.md#3-goals-and-success-metrics):
  all five levels can be played from start to finish, saved and resumed.
- **A complete game** → All Must requirements below are met, including audio
  (G33).
- **A readable example** → A developer who knows Rust can follow the
  walkthrough (G36) and find where each engine feature is used.

## 4. Target users and use cases

- **Primary user:** the author, as the player who tests the engine through the
  game.
- **Secondary users:** developers learning the engine, who read the game's code
  and walkthrough.
- **Key scenarios:**
  1. *Playing* - play the five levels in order, save in the middle of a level,
     and resume later.
  2. *Learning* - read the walkthrough, then follow one feature (for example,
     uncovering tiles) from the rules to the engine calls.

## 5. Scope

### In scope

- The game rules in [Requirements](#6-requirements).
- The game's own meshes, sprites, sounds, music and level data.
- A walkthrough for developers.

### Out of scope / non-goals

- Engine features. The game asks for them in the [engine
  PRD](https://github.com/isomancy-project/isomancy/blob/master/docs/PRD.md#6-requirements).
- Releasing to outside players: packaging, installers and store pages.
- Platforms other than Linux, which the engine also does not support yet.
- Input other than the keyboard.
- Level editors. Villages are data files, and minefields are generated.

## 6. Requirements

Priority: **Must** (blocks completion) · **Should** (wanted, can slip) ·
**Could** (nice to have).

All game rules are **Must**. Their wording comes from the engine's v1 design.

### Goal

- G1 - There are five small levels. Each has a generated minefield, plus its own
  hand-made village and NPCs.
- G2 - **Winning a level:** uncover every safe tile outside the fence, and give
  every collectible to the right NPC. These can be done in any order.
- G3 - **Hitting a mine:** the level restarts with a new seed. Items, deliveries
  and points from that attempt are lost, but points from completed levels are
  kept.
- G4 - Delivering collectibles earns extra points.
- G5 - After the fifth level, the game shows the final score.

### Movement and jumping

Distances are in world units. The centers of neighboring tiles are 1 unit apart.

- G6 - Movement is smooth and does not snap to tiles.
- G7 - A, D and the four diagonals cross tile edges. W and S point at tile
  corners. Diagonals are 60° from A or D on the ground, which looks like 45° on
  screen.
- G8 - A jump covers a fixed distance, starting at **1.7 units**. Its direction
  cannot change in the air. Without a direction held, the player jumps straight
  up.
- G9 - The distance lets the player jump over one tile:
  - It must be more than 1.5 units to get from a tile's center past its
    neighbor.
  - It must be less than √3 (about 1.73) units, or a W/S jump could clear two
    tiles in a row.
- G10 - Off-center jumps in the other six directions may also pass over the
  corners of extra tiles. This is allowed.

### Uncovering tiles

- G11 - The tile under the player's center is uncovered while they are on the
  ground. Tiles they jump over stay covered.
- G12 - An uncovered safe tile shows how many of its six neighbors have mines,
  or nothing if there are none.
- G13 - Uncovering a blank tile also uncovers its neighbors. This continues from
  each new blank tile, but never crosses the fence.
- G14 - The player can flag covered tiles next to the one they are on. Flags are
  optional and do not protect the player: stepping on a flagged tile still
  uncovers it.

### Collectibles

- G15 - Each collectible's tile is chosen when the level is generated, but the
  collectible stays hidden while the tile is covered.
- G16 - When its tile is uncovered, the collectible pops up. This also happens
  when the tile is uncovered by a neighboring blank tile. Since winning requires
  uncovering every safe tile outside the fence, every collectible can be found.
- G17 - They are only picked up when the player reaches them, not when their
  tile is uncovered.
- G18 - They can be picked up before the village is found, and are kept until
  they are delivered or the level restarts.

### Village

Each village has a fixed size and a random position. From outside to inside, its
edge looks like this:

```text
field | mine wall | number ring | fence | village
field | ====== carpet ========= | gate  | village
```

- G19 - The mine wall surrounds the number ring, except for a gap around the
  carpet. For a straight-sided wall away from that gap, the ring shows 2s along
  its sides and 3s at its outer corners, unless mines beyond the wall are close
  enough to count.
- G20 - The carpet leads through the gap to the gate. Neither it nor any tile
  touching it has a mine. Every carpet tile is therefore blank, so uncovering
  one also uncovers the rest and shows the way to the gate.
- G21 - There are no mines in the village or number ring.
- G22 - The village stays hidden until the player reaches the number ring, or
  the part of the carpet that crosses it. This also applies if they jumped over
  the wall.
- G23 - After that, the gate is the only way in. The fence is too high to jump.

### Village cutscene

- G24 - The cutscene takes place on the same map and plays once per attempt:
  1. Player input is locked.
  2. The camera moves to the village. The ground shakes and the buildings rise.
  3. The view cuts to the village sign at the gate, and the player walks in past
     it.
  4. The player reaches the village center and regains control.
- G25 - The walking path and village center have no obstacles.
- G26 - Building collisions turn on before the player regains control.
- G27 - Skipping the cutscene has the same result as watching it.

### Level generation

- G28 - Levels are generated in this order:
  1. Place the village with its edge and carpet. All of it must fit inside the
     map, with room to reach the carpet from outside the wall.
  2. Choose a start tile outside the wall. Neither it nor its neighbors have
     mines.
  3. Add the other mines one at a time. Skip any that would cut off a safe tile.
  4. Choose random safe tiles outside the fence for the collectibles, but not
     the start tile or carpet.
- G29 - **There must be no closed ring of mines.** From the start, the player
  must be able to reach the gate and every safe tile outside the fence without
  jumping. Players may still have to guess where mines are.

### Saving

- G30 - The game can be saved and resumed in the middle of a level. A save
  includes the level's finished layout and state, as well as progress from
  completed levels.
- G31 - Saving the layout, not just its seed, means that changes to the
  generator do not alter existing saves.

### Controls, audio and assets

- G32 (Must) - The game is played with the keyboard only.
- G33 (Must) - The game plays sound effects and looping music.
- G34 (Must) - Every asset is made by the author or is public domain (CC0).
  CC0 assets are listed with their source in the repository.

### As an example

- G35 (Must) - The game rules (G1-G31) run and are tested without a window.
- G36 (Must) - A walkthrough explains how the game is built on the engine, and
  links to the code for each engine feature it uses.

### Project

- G37 (Must) - The game is licensed under MIT OR Apache-2.0, like the engine.
- G38 (Must) - The game runs on Linux.

## 7. Constraints and dependencies

- The game needs the engine features from the engine's milestones 7-11 (see
  [Milestones](#10-milestones)).
- The game uses a released version of the engine, named by its tag in
  [Cargo.toml](../Cargo.toml). A game milestone is complete only once the
  engine features it needs are released. Until then, the game can use a local
  copy of the engine (see the [README](../README.md#using-a-local-engine)).
- Setup, tools and code rules come from the engine. See its
  [README](https://github.com/isomancy-project/isomancy#setup).

## 8. Assumptions and risks

### Assumptions

- The engine reaches each milestone before the game needs it.
- Making the meshes, sprites and sounds (or finding CC0 ones) fits the author's
  time.

### Risks

- **Generation is slow or fails.** Skipping mines that cut off safe tiles (G28)
  may need many tries on small maps. Mitigation: test generation with many
  seeds in milestone 8.
- **Engine work slips into the game.** Features other games could use belong in
  the engine. Mitigation: each milestone design says which side owns each part.

## 9. Open questions

- **Q1 - Level numbers:** map size, mine count, village size, and how many
  collectibles and NPCs each level has. Decide in milestones 8 and 9. Owner:
  author.
- **Q2 - Points:** how many points a delivery earns, and whether anything else
  scores. Decide in milestone 9. Owner: author.
- **Q3 - Keys:** which keys jump, flag, talk, save and skip cutscenes. Decide in
  milestones 8-10. Owner: author.

## 10. Milestones

The game grows with the engine's
[milestones](https://github.com/isomancy-project/isomancy/blob/master/docs/PRD.md#10-milestones):

1. **Project** (engine milestone 6) - the project, this PRD, the README and the
   demo.
2. **Minefield** (8) - G1, G3, G6-G16, G28, G29, G32 and G35, without a village.
3. **Village** (9) - G2, G4, G17-G27 and G36.
4. **Full game** (10) - G5, G30 and G31.
5. **Audio** (11) - G33. The game is complete once all Must requirements and
   goals are met.

G34, G37 and G38 apply from the start.
