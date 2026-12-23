"""Shows pictures enlarged, to look at them while drawing."""

import sys

from PIL import Image

from core import rgba


def enlarge(picture, path, scale=4, back=(92, 60, 108)):
    image = Image.fromarray(rgba(picture), "RGBA")
    ground = Image.new("RGBA", image.size, (*back, 255))
    ground.alpha_composite(image)
    ground.resize((image.width * scale, image.height * scale), 0).convert("RGB").save(path)


if __name__ == "__main__":
    source = Image.open(sys.argv[1]).convert("RGBA")
    scale = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    ground = Image.new("RGBA", source.size, (92, 60, 108, 255))
    ground.alpha_composite(source)
    ground.resize((source.width * scale, source.height * scale), 0).save(sys.argv[2])
