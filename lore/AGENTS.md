# Lore Agent Notes

## Overview
`lore/` is the design bible for the Sky Hopper fantasy world. It is not loaded
at runtime. It describes the valley, its two cities, the races, the creatures,
the relations and the open questions.

## Boundaries
- Does: races, places, bestiary, items (weapons, clothing, tools), relations,
  timeline, glossary, open questions.
- Does not: change gameplay, scenes, levels, Rust simulation or tests.
- Does not: override `levels/AGENTS.md` or the root `AGENTS.md`.
- Does not: read `levels/*.json` or mirror level coordinates. Gameplay facts
  stay in the game; lore stays in `lore/`.

## Rules
- Follow [FORMAT.md](FORMAT.md).
- One entity per file. Filenames are lowercase kebab-case.
- Use statuses: `канон`, `черновик`, `предложение`, `легенда`.
- Do not silently change canon. Propose first, then edit.
- Every proper noun goes to [glossary.md](glossary.md).
- All inter-race relations live in [relations.md](relations.md); keep the
  matrix symmetric.
- Update the index in [README.md](README.md) when adding a page.
- Write in Russian, in the style of the existing docs.

## Illustrations
- Illustrations are lore-only. They never become game assets: Godot visuals
  stay code-drawn with `_draw()`, and the root `AGENTS.md` still forbids
  external art.
- Generate without neural networks: hand-written SVG or deterministic Pillow
  scripts such as `illustrations/render.py`. No image models, no prompt dumps.
- Every image is reproducible. Its script and run command live next to it;
  do not commit a binary without a source.
- An image does not create canon. Labels and names must already exist in
  [glossary.md](glossary.md); write the text first, draw second.
- Style: muted palette, diagrammatic clarity, no photorealism, no real-world
  religious or political symbols.
- Record the status (`черновик`/`канон`) in the illustration index.

## Verification
- Relative links resolve.
- Every new name is in the glossary.
- The relations matrix is symmetric.
- `## В игре` is filled or the page is tagged `#фон`.
- No fact is retold in full on several pages.
- Every image in `illustrations/` regenerates from its committed script.
- Every label on an image has a glossary entry.
