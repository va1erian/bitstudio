"""Makes models of the garden. Run by `make.py` with the folder for the renders and names."""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
# `skin.py` was made for the figures of Emberfall Undergrounds.
sys.path[:0] = [str(HERE), str(HERE.parent / "clay"), str(HERE.parent / "undergrounds_art")]

import bpy  # noqa: E402, F401 - `bmesh` is found only after it

import bake  # noqa: E402
import buildings  # noqa: E402
import cars  # noqa: E402
import grounds  # noqa: E402
import pickups  # noqa: E402
import plan  # noqa: E402
import props  # noqa: E402
import words  # noqa: E402

MODELS = {**cars.MODELS, **props.MODELS, **buildings.MODELS, **grounds.MODELS, **words.MODELS, **pickups.MODELS,
          "ramp": lambda: props.ramp_model(plan.RAMP_LONG, plan.RAMP_WIDE, plan.RAMP_HIGH)}
ROUND = cars.ROUND | props.ROUND | pickups.ROUND
LAWN = (0.10, 0.20, 0.04)


def main(renders: pathlib.Path, names: list[str]) -> None:
    for name in names:
        turns = name in ROUND
        bake.new_scene(None if turns else LAWN)
        model = MODELS[name]()
        model.join()
        if not model.sheet:
            model.drop_hidden(ground=not turns)
        bake.bake(model, renders, name)
        print(name, len(model.few.faces), "faces", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--list"]:
        print(*MODELS)
    else:
        main(pathlib.Path(sys.argv[1]), sys.argv[2:])
