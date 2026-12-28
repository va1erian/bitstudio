"""Asks Google's Nano Banana 3 for pictures, and keeps every answer.

The model takes no seed, so an answer that is lost cannot be had again. Each is kept under
a name made from all that was asked, and the same question is answered from there for free.

Request and answer: https://ai.google.dev/gemini-api/docs/image-generation (Interactions API).
"""

import base64
import binascii
import hashlib
import http.client
import io
import json
import os
import pathlib
import urllib.error
import urllib.request

from PIL import Image

from faults import Fault

ROOT = pathlib.Path(__file__).resolve().parents[2]
KEPT = ROOT / ".pixel_forge"
MODEL = "gemini-nano-banana-3"
URL = "https://generativelanguage.googleapis.com/v1beta/interactions"
KEY = "GOOGLE_AI_APIKEY"
# A large picture takes about a minute, and more when many people ask.
PATIENCE = 400


def key():
    """The key from the environment, or from the next `.env` above this repository."""
    if os.environ.get(KEY):
        return os.environ[KEY]
    for folder in (ROOT, *ROOT.parents):
        path = folder / ".env"
        if path.is_file():
            try:
                # Windows tools put a mark before the first name, which is no part of it.
                text = path.read_text(encoding="utf-8-sig")
            except (OSError, UnicodeDecodeError) as error:
                raise Fault(f"{path} cannot be read; it has to be UTF-8: {error}") from error
            for line in text.splitlines():
                name, _, value = line.partition("=")
                if name.strip() == KEY and value.strip():
                    return value.strip().strip("\"'")
    raise Fault(f"no {KEY} in the environment or in a .env file")


def png(picture):
    """A picture as the bytes of a PNG file."""
    out = io.BytesIO()
    picture.save(out, "PNG")
    return out.getvalue()


def question(prompt, pictures, aspect, size, clear):
    """The body of a request."""
    shown = [{"type": "image", "mime_type": "image/png", "data": base64.b64encode(png(p)).decode()} for p in pictures]
    return {
        "model": MODEL,
        "input": [*shown, {"type": "text", "text": prompt}],
        "response_format": {
            "type": "image",
            "background": "transparent" if clear else "opaque",
            "mime_type": "image/png",
            "aspect_ratio": aspect,
            "image_size": size,
        },
    }


def place(body, take):
    """Where the answer to a question is kept. `take` tells apart answers to the same one."""
    asked = json.dumps([body, take], sort_keys=True).encode()
    return KEPT / f"{hashlib.sha256(asked).hexdigest()[:20]}.png"


def picture_in(answer):
    """The bytes of the last picture of an answer."""
    steps = answer.get("steps") if isinstance(answer, dict) else None
    found = None
    for step in steps if isinstance(steps, list) else []:
        parts = step.get("content") if isinstance(step, dict) and step.get("type") == "model_output" else None
        for part in parts if isinstance(parts, list) else []:
            if isinstance(part, dict) and part.get("type") == "image" and isinstance(part.get("data"), str):
                found = part["data"]
    if found is None:
        status = answer.get("status") if isinstance(answer, dict) else None
        raise Fault(f"the answer holds no picture (status: {status}): the request may have been declined")
    try:
        return base64.b64decode(found, validate=True)
    except binascii.Error as error:
        raise Fault(f"the picture in the answer is damaged: {error}") from error


def send(body):
    """Asks, and gives the bytes of the picture."""
    headers = {"x-goog-api-key": key(), "Content-Type": "application/json", "Api-Revision": "2026-05-20"}
    request = urllib.request.Request(URL, json.dumps(body).encode(), headers)
    try:
        with urllib.request.urlopen(request, timeout=PATIENCE) as reply:
            return picture_in(json.load(reply))
    except urllib.error.HTTPError as error:
        raise Fault(f"Google answered {error.code}: {error.read().decode(errors='replace')[:600]}") from error
    except (OSError, ValueError, http.client.HTTPException) as error:
        raise Fault(f"no usable answer from Google: {error}") from error


def opened(data):
    """The picture that some bytes are."""
    try:
        return Image.open(io.BytesIO(data)).convert("RGBA")
    except (OSError, SyntaxError, Image.DecompressionBombError) as error:
        raise Fault(f"the answer is not a picture: {error}") from error


def ask(body, take):
    """The picture for a question, from what was kept if it was asked before."""
    path = place(body, take)
    if not path.is_file():
        data = send(body)
        opened(data)
        KEPT.mkdir(exist_ok=True)
        path.write_bytes(data)
    return opened(path.read_bytes())
