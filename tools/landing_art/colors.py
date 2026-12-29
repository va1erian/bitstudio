"""The colours of Hard Landing. Each is one that a Mega Drive has, so that all machines
show the same.

Sprites have two palettes: one for the hero, fire and letters, which is there in every
stage, and one for the enemies, of which there are two: the army's and the brood's."""

HERO = {
    "k": (0, 0, 0),
    "w": (255, 255, 255), "y": (255, 255, 116), "o": (255, 172, 0), "r": (255, 87, 0), "d": (172, 0, 0),
    "m": (87, 0, 0),
    "s2": (206, 144, 116), "s1": (144, 87, 52),
    "b": (116, 206, 255),
    "n2": (116, 144, 87), "n1": (52, 87, 52),
    "g3": (172, 172, 172), "g2": (116, 116, 116), "g1": (52, 52, 52),
}
ARMY = {
    "k": (0, 0, 0),
    "w": (206, 206, 206), "a": (255, 172, 0),
    "t4": (172, 172, 172), "t3": (116, 116, 144), "t2": (87, 87, 87), "t1": (52, 52, 52),
    "c3": (206, 52, 52), "c2": (116, 0, 0), "c1": (52, 0, 0),
    "u3": (172, 144, 116), "u2": (116, 87, 87), "u1": (87, 52, 52),
    "s2": (206, 144, 116), "s1": (116, 87, 52),
}
BROOD = {
    "k": (0, 0, 0),
    "w": (255, 255, 255), "a": (255, 206, 0),
    "f4": (206, 144, 144), "f3": (172, 87, 87), "f2": (116, 52, 52), "f1": (52, 0, 0),
    "n3": (206, 206, 172), "n2": (144, 116, 87), "n1": (87, 87, 52),
    "v3": (116, 87, 144), "v2": (87, 52, 87), "v1": (52, 0, 52),
    "e2": (172, 206, 52), "e1": (87, 116, 0),
}

# What a material looks like: the palette, and its colours from the dark to the light; how
# rough and how much of a metal it is; and whether it shines by itself.
LOOKS = {
    # The hero.
    "skin": (HERO, "m s1 s2 s2", 0.6, 0), "hair": (HERO, "k k g1 s1", 0.5, 0),
    "armour": (HERO, "k g1 n1 n2", 0.5, 0.1), "cloth": (HERO, "k g1 n1 n1 n2", 0.8, 0),
    "gear": (HERO, "k g1 g2 g3", 0.4, 0.2), "gun": (HERO, "k g1 g1 g2 g3 w", 0.3, 0.5),
    "scarf": (HERO, "k m d d r", 0.8, 0), "boot": (HERO, "k k g1 g2", 0.5, 0),
    "hot": (HERO, "o y w w", 0.5, 0), "cool": (HERO, "g2 b b w", 0.5, 0), "ember": (HERO, "d r o y", 0.5, 0),
    "brass": (HERO, "m s1 o y", 0.3, 0.4), "white": (HERO, "g1 g2 g3 w", 0.4, 0),
    # The army.
    "steel": (ARMY, "k t1 t2 t3 t4", 0.3, 0.4), "dark": (ARMY, "k k t1 t2", 0.4, 0.2),
    "red": (ARMY, "k c1 c2 c3", 0.35, 0.1), "olive": (ARMY, "k u1 u2 u3", 0.6, 0),
    "face": (ARMY, "c1 s1 s2 s2", 0.6, 0), "lamp": (ARMY, "a w w w", 0.5, 0), "lens": (ARMY, "c2 c3 a w", 0.2, 0),
    "pale": (ARMY, "t1 t2 t4 w", 0.4, 0), "stripe": (ARMY, "u1 s1 a a", 0.5, 0),
    # The brood.
    "flesh": (BROOD, "k f1 f2 f3 f4", 0.25, 0), "raw": (BROOD, "f1 f2 f3 f4", 0.2, 0),
    "bone": (BROOD, "f1 n1 n2 n3", 0.4, 0), "hide": (BROOD, "k v1 v2 v3", 0.25, 0),
    "slime": (BROOD, "v1 e1 e2 w", 0.15, 0), "tooth": (BROOD, "n1 n2 n3 w", 0.3, 0),
    "eye": (BROOD, "e1 a w w", 0.2, 0), "void": (BROOD, "k k k v1", 0.4, 0),
    "rag": (BROOD, "k v1 n1 n2", 0.8, 0), "iron": (BROOD, "k v1 n1 n2", 0.4, 0.3),
}
# How much the number of one look is above that of the one before, in the render that
# tells them apart.
STEP = 6


def ramp(look: str) -> list[tuple]:
    palette, names, *_ = LOOKS[look]
    return [palette[name] for name in names.split()]
