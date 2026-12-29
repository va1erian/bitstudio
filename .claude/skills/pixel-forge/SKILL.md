---
name: pixel-forge
description: Paint sprites, walkers, props, ground tiles, level pieces and scenes for a BitStudio game with Google's Nano Banana 3 through tools/pixel_forge, reduced to console palettes. Use it when somebody wants AI-painted pixel art, mentions Pixel Forge or Nano Banana, edits a recipe in tools/pixel_forge/recipes, or has trouble with GOOGLE_AI_APIKEY. For pictures rendered from 3D models use render-3d-art.
---
# Pixel Forge

A recipe says what is to be seen. The tool asks Google's image model for it, finds the grid of pixels in the answer, and turns it into a picture
in the palettes of the game. All kinds of pictures and their fields are in [the README of the tool](../../../tools/pixel_forge/README.md). Read it before you write a recipe.

```bash
pip install numpy pillow                                                              # and Python 3.11 or later
python tools/pixel_forge/make.py tools/pixel_forge/recipes/emberfall.toml             # makes all again: free, needs no key
python tools/pixel_forge/make.py tools/pixel_forge/recipes/emberfall.toml tinker --paint   # asks Google: costs money
```

## The key

Only `--paint` needs one: **`GOOGLE_AI_APIKEY`**, in the environment or in a file `.env` in this repository or in any folder above it.
Without it the tool says `no GOOGLE_AI_APIKEY in the environment or in a .env file`. Then stop and tell the person how to add it:

1. Make a key in [Google AI Studio](https://aistudio.google.com/apikey), in a project with billing, as Google's image models have no free tier.
2. **On their own computer:** a line `GOOGLE_AI_APIKEY=...` in `.env`, which git ignores.
3. **In a cloud session of Claude Code:** in the settings of the environment.
   - As an environment variable `GOOGLE_AI_APIKEY`. It is there from the next session on.
   - Or as a network secret for `generativelanguage.googleapis.com`, sent as the header `x-goog-api-key`. The proxy then puts in the real key, but the tool
     still wants the variable to be there, so set it to a placeholder: `GOOGLE_AI_APIKEY=placeholder python tools/pixel_forge/make.py ...`
   - The environment has to allow the host `generativelanguage.googleapis.com`.

**Never ask for the key in a chat, print it, or write it into a recipe, a skill, a commit or a log.** To see whether it is there:
`[ -n "$GOOGLE_AI_APIKEY" ] && echo set`. That says nothing of a key in `.env`, which the tool finds by itself.

## What it costs

Each name with `--paint` is one paid picture, about 8 cents when the README was written; [Google's prices](https://ai.google.dev/gemini-api/docs/pricing) may have changed.

- Paint what the person has asked for. For more than a few pictures, or many new takes, say first how many it will be.
- **The same question is answered from `.pixel_forge/` for free.** The model has no seed, so an answer that is lost cannot be had again. Do not delete that folder. It is not in git.
- Any change of what is asked is a new question, and is paid for: the texts, `style`, the palette, the `like` pictures, `take`, and **a single pixel of the template**.
- What was painted is kept small in `tools/pixel_forge/sources/<recipe>/`. **Commit it**: from there, and from the template if there is one, all else is made again without a key.

## The way of a picture

1. **Write the recipe**, or add a `[[picture]]` to that of the game: `project`, `style`, `[palettes]`, then `name`, `kind`, `palettes`, `like`, `what`. Take the
   palettes from the game (`tools/<game>_art`), at most 15 colours each, all different on a Mega Drive.
2. **Paint one** with `--paint`, and look at `.pixel_forge/preview/<name>.png`, which has what was painted above what the game gets. Walkers are there as a GIF too.
3. **Judge it yourself.** The checks find a wrong grid, a missing frame and a colour too many. They do not see a third arm, a gun in the wrong hand or feet that slide.
4. If it is wrong, change `what` if the words were at fault, or set `take = 2` if it was bad luck. Then `--paint` again.
5. **Look at it in the game**, and run `python tools/test_pixels.py`. For Hard Landing also `python tools/test_landing.py` and `python tools/test_landing_colours.py`.
6. Commit the recipe, its source, the picture, and for `pieces` and `poses` the template in `tools/pixel_forge/templates/<recipe>/`, together.

## Which kind

| Wanted | Kind |
|---|---|
| Somebody who walks in a game seen from above, 24x32 | `walk`, with one of the game's own people as `like` |
| Trees, signs, wells | `props` |
| Grass, paths, water and their borders | `ground` |
| Parts of a level seen from the side | `pieces`, over a template; with `scratch = true` without one |
| Somebody with many poses | first `design`, then `poses` over a chart |
| A full screen | `scene`, best `[320, 180]` |

## What was learnt

- **Say what is there, in plain words with colours in hex**, and for ground its layers from above to below. Say also what must not be there: "no masonry, no round boulders".
- **Pictures in `like` count for more than words.** Show finished art of the same game. A coarse picture there gives a coarse answer.
- **A rough render as a template is seen through the paint.** It is good for things with a clear outline. Ground, sky and clouds are better from `scratch`.
- **Whoever moves takes two steps.** The `design` says what they look like. The chart, in flat colours without light, says where hands, feet and gun are. A stiff chart gives a stiff
  sprite, so make its poses larger than life.
- **A colour needs its shade in the palette**, or it stays flat. Skin beside a brown that is too dark does.
- **Keep to a canvas of 256 pixels in width** for pieces, and to that of the scene for what stands before a scene. Else one of them is coarser.

Templates and charts come from 3D models (skill `render-3d-art`, which also says how to set up Blender). For Hard Landing, **leave out the first two steps if the
models are as they were**: another version of Blender moves a few pixels of the template, and then the answer that was kept no longer counts.

```bash
# Renders all pieces of the picture, each with -0 behind its name.
"${BLENDER:-blender}" --background --python tools/landing_art/render.py -- target/landing_art bunker-0 crate-0 bags-0 pier-0 drums-0 hedgehog-0 wire-0 stump-0
python tools/landing_art/templates.py coast_things   # lays out its template
python tools/pixel_forge/make.py tools/pixel_forge/recipes/hard_landing.toml coast_things --paint
python tools/landing_art/make.py --reduce coast   # builds the stage: what is in painted/ goes before its render
python tools/landing_art/fine.py coast            # the same with more colours for the SNES and the PC, from sources/
```

## When it says no

| It says | Do |
|---|---|
| `the squares are not even enough`, `the model has shrunk its picture`, `not the size that was asked for` | another `take`. If it happens again, a canvas nearer to 256x256, or to `[320, 180]` for a scene |
| `is not what the recipe made last` | somebody has drawn in the picture, or the recipe has changed. Find out which. `--replace` loses what was drawn, so ask before you use it on somebody's work |
| `was never painted: add --paint` | there is no source yet, and it costs money |
| `Google answered 400` or `403` | the key is wrong, has no billing or may not use the model. The answer of Google follows |
| `Google answered 429` | too many at once, or the quota is used up. Wait, and do not try in a loop |
| `the answer holds no picture` | the request may have been declined. Change the words |

A picture that is finished by hand leaves the recipe and `sources/`, as the tests compare the two.
