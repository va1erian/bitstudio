"""What becomes of a painting of pieces, poses or a scene: the few colours of its palettes, and its parts, each
where it belongs. The same for consoles that show more colours, which get those that were painted."""

import numpy as np

import pieces
from colour import fit, oklab
from faults import Fault
from likeness import opened, template
from tidy import without_crumbs, without_noise, without_pinholes

# How much of a painted colour is that of the dots beside it which became the same colour: the model paints
# each square of an even area a little differently. What is further off than `EDGE` is a shade of its own.
CALM, EDGE = 0.5, 0.05


def tidy(picture):
    """A picture in its last colours without what no artist would have left."""
    return without_noise(without_pinholes(without_crumbs(picture)))


def repainted(wish, small, full=False):
    """The pieces or poses of a template, each by its name, and with all colours that were painted if it is `full`."""
    painted = without_crumbs(pieces.on_canvas(small, *wish.size))
    whole = tidy(fit(painted, wish.palettes))
    if full:
        # The parts are found in the few colours, so that both have the same shape. The others go along behind them.
        whole = np.dstack([whole, unreduced(painted, whole)])
    found = pieces.cut(whole, wish.parts, template(wish)) if wish.template else pieces.cut_free(whole, wish.parts)
    return {name: laid_open(dots) for name, dots in found.items()} if full else found


def laid_open(dots):
    """The colours that went along with those of a part, and what of it is solid."""
    return np.dstack([dots[..., 4:], dots[..., 3]])


def staged(wish, small, full=False):
    """The part of a scene that is shown, in which each tile has one of the palettes."""
    (x, y), (wide, high) = wish.parts[0].at, wish.parts[0].size
    shown_part = small[y : y + high, x : x + wide]
    if shown_part.shape[:2] != (high, wide) or not shown_part[..., 3].all():
        raise Fault(f"{wish.name}: the scene has gaps or is too small; ask again with another `take`")
    whole = without_noise(fit(shown_part, wish.palettes, (8, 8)))
    return np.dstack([unreduced(shown_part, whole), whole[..., 3]]) if full else whole


def unreduced(painted, whole):
    """The colours of a painting that became the picture `whole`. A dot that was a hole or noise gets the colour of those
    beside it."""
    high, wide = whole.shape[:2]
    lab, own = oklab(painted[..., :3]), painted[..., 3] > 0
    padded = [np.pad(each, ((1, 1), (1, 1), (0, 0))[: each.ndim]) for each in (painted[..., :3].astype(float), lab, own, whole)]
    far_off = np.linalg.norm(oklab(whole[..., :3]) - lab, axis=2)
    total, count = np.zeros((high, wide, 3)), np.zeros((high, wide, 1))
    for down, right in ((0, 1), (2, 1), (1, 0), (1, 2)):
        color, look, solid, kind = (each[down : down + high, right : right + wide] for each in padded)
        alike = solid & (kind == whole).all(2) & (~own | (far_off > EDGE * 3) | (np.linalg.norm(look - lab, axis=2) < EDGE))
        total += color * alike[..., None]
        count += alike[..., None]
    beside = np.where(count > 0, total / np.maximum(count, 1), whole[..., :3])
    # Noise is what differs from its few colours and has neighbours that do not.
    lost = ~own | (far_off > EDGE * 3) & (count[..., 0] >= 3)
    part = np.where(lost, 1.0, np.where(count[..., 0] > 0, CALM, 0.0))[..., None]
    return np.round(painted[..., :3] * (1 - part) + beside * part).astype(np.uint8)


def paintings(wishes, sources):
    """All pieces, poses and scenes of a recipe in full colours, by the names of their pictures. `sources` is where
    their paintings are kept."""
    found = {}
    for name, wish in wishes.items():
        if wish.kind not in ("pieces", "poses", "scene"):
            continue
        small = opened(sources / f"{name}.png")
        if wish.kind == "scene":
            found[name] = staged(wish, small, True)
        else:
            parts = repainted(wish, small, True)
            found |= parts if wish.kind == "pieces" else {name: np.hstack(list(parts.values()))}
    return found
