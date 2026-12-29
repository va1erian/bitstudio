"""Makes the recordings of the example games from a SoundFont, with `rivet sample`:

    cargo build --release -p rivet-cli
    python tools/make_game_samples.py <font.sf2>

The games were made with MuseScore_General.sf2, whose licence is in
`LICENSE-SAMPLES.md`. Another General MIDI font works too, but would need other
levels. A Super Nintendo has 64 KiB for all recordings of a game, so the more
a game has, the shorter they are here. Its games also start later, the more there is."""

import struct
import subprocess
import sys
import tempfile
import wave
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
RIVET = ROOT / "target/release/rivet"
# The loudest sample there can be, and the window that loudness is measured in.
PEAK = 0.95
# How far drums are pressed against it to be louder, in decibels, and what plays tunes.
DRUMS_PRESSED = 9
TUNES_PRESSED = 5
WINDOW = 4096
# Samples per second, as `rivet sample` makes them.
RATE = 32_000
# Many voices swell and fade against each other. How loud they are is measured over this
# part of a second, which is longer than their lowest wave.
MANY_VOICES = ("strings", "choir", "brass")
STEADY = 25

# Preset, note, whether it goes on while held, and how loud it is, in decibels. That is
# what the instrument of the language has whose place it takes, so songs stay balanced, or
# as near as it gets.
SOUNDS = {
    "flute": ("0:73", "D5", True, -15),
    "brass": ("0:61", "A4", True, -15),
    "strings": ("0:48", "A4", True, -17),
    "choir": ("0:52", "C4", True, -19),
    "reed": ("0:71", "D4", True, -15),
    "organ": ("0:19", "C4", True, -20),
    "lead": ("0:80", "A3", True, -18),
    "growl": ("0:38", "C3", True, -23),
    "overdrive": ("0:30", "E4", True, -18),
    "bass": ("0:33", "A2", True, -21),
    "harp": ("0:46", "A4", False, -19),
    "guitar": ("0:25", "A3", False, -20),
    "piano": ("0:0", "C4", False, -18),
    "bell": ("0:8", "C6", False, -16),
    "tom": ("0:117", "G3", False, -18),
    "hit": ("0:55", "C4", False, -21),
    "kick": ("128:16", "36", False, -29),
    "snare": ("128:16", "38", False, -21),
    "hat": ("128:0", "42", False, -25),
    "stick": ("128:0", "37", False, -29),
    "block": ("128:0", "77", False, -27),
}

# Effects, which General MIDI has few of, are made of several notes at once. Each has a
# preset, a note, how fast it is played, or from and to how fast, and how loud, in decibels.
EFFECTS = {
    "punch": (-23, [("128:16", "41", 1.0, 0), ("128:0", "39", 0.7, -4)]),
    "step": (-39, [("0:115", "C5", 0.45, 0), ("128:40", "38", 0.7, -6)]),
    "door": (-27, [("0:115", "C5", 0.35, 0), ("8:116", "C3", 1.0, -3)]),
    "crash": (-18, [("128:0", "52", 0.8, 0), ("0:127", "C4", 0.8, -2)]),
    "laser": (-19, [("0:80", "A4", (5.0, 0.5), 0)]),
    "explosion": (-22, [("0:127", "C4", 0.45, 0), ("8:116", "C3", 0.7, 0)]),
    "thunder": (-18, [("0:127", "C4", 0.22, 0), ("0:116", "C3", 0.6, -3)]),
}

# The recordings of each game, and their longest, in seconds.
GAMES = {
    "bricks": {
        "lead": 0.35, "strings": 0.6, "harp": 0.6, "bell": 0.6, "bass": 0.6, "reed": 0.4,
        "brass": 0.5, "overdrive": 0.5, "kick": 0.3, "snare": 0.3, "hat": 0.12,
        "laser": 0.2, "explosion": 0.8,
    },
    "chess": {
        "strings": 0.5, "harp": 0.5, "bell": 0.45, "bass": 0.5, "reed": 0.35, "brass": 0.4,
        "growl": 0.3, "stick": 0.15, "block": 0.15, "hit": 0.45,
    },
    "copper": {
        "harp": 0.8, "bass": 0.7, "kick": 0.4, "snare": 0.4, "hat": 0.18,
    },
    "emberfall": {
        "flute": 0.3, "brass": 0.35, "strings": 0.35, "choir": 0.35, "reed": 0.25,
        "organ": 0.3, "growl": 0.25, "bass": 0.35, "harp": 0.4, "guitar": 0.4,
        "piano": 0.4, "bell": 0.45, "kick": 0.2, "snare": 0.2, "hat": 0.1,
        "punch": 0.25, "door": 0.25, "stick": 0.1, "thunder": 0.5,
    },
    "lawn": {
        "guitar": 0.8, "bass": 0.7, "brass": 0.6, "bell": 0.6, "kick": 0.4, "snare": 0.4,
        "hat": 0.15,
    },
    "rally": {
        "overdrive": 0.7, "guitar": 0.8, "bass": 0.7, "brass": 0.6, "bell": 0.6,
        "kick": 0.4, "snare": 0.4, "hat": 0.15, "crash": 0.6,
    },
    "shapes": {
        "harp": 0.8, "bass": 0.7, "kick": 0.4, "snare": 0.4, "hat": 0.18,
    },
    "tether": {
        "brass": 0.5, "choir": 0.6, "strings": 0.6, "harp": 0.6, "bass": 0.6, "bell": 0.5,
        "guitar": 0.4, "growl": 0.4, "lead": 0.3, "kick": 0.3, "snare": 0.3, "hat": 0.12,
        "step": 0.2, "crash": 0.5,
    },
}


def loudness(samples, rate):
    """Of the loudest part, in decibels, with little weight on what is hardly heard."""
    hertz = np.fft.rfftfreq(WINDOW, 1 / rate)
    weight = hertz**2 / (hertz**2 + 300**2) / (1 + (hertz / 9000) ** 2)
    samples = np.pad(samples, (0, max(0, WINDOW - len(samples))))
    parts = [samples[at : at + WINDOW] for at in range(0, len(samples) - WINDOW + 1, 1024)]
    power = [(abs(np.fft.rfft(part * np.hanning(WINDOW)) * weight) ** 2).sum() for part in parts]
    return 10 * np.log10(max(power) / WINDOW**2)


def balance(path, wanted, pressed):
    """Makes a file as loud as it should be, as far as its peak allows, or `pressed`
    decibels more. Everything but the samples stays as it is, such as the part that
    repeats."""
    with wave.open(str(path)) as file:
        rate, data = file.getframerate(), file.readframes(file.getnframes())
    samples = np.frombuffer(data, "<i2") / 32768
    room = PEAK / abs(samples).max()
    gain = min(10 ** ((wanted - loudness(samples, rate)) / 20), room * 10 ** (pressed / 20))
    samples = samples * gain
    if gain > room:
        samples = PEAK * np.tanh(samples / PEAK)
    scaled = np.round(samples * 32768).astype("<i2").tobytes()
    whole = path.read_bytes()
    path.write_bytes(whole.replace(data, scaled, 1))
    return loudness(samples, rate)


def loop_of(data):
    """The first and the last sample of the part of a WAV file that repeats."""
    at = data.index(b"smpl") + 8 + 36
    return struct.unpack("<II", data[at + 8 : at + 16])


def steady(path):
    """Makes the part that repeats as loud all the way through. A Super Nintendo has only
    room for a fifth of a second of a choir, and if that swells, a long note trembles."""
    whole = path.read_bytes()
    with wave.open(str(path)) as file:
        rate, data = file.getframerate(), file.readframes(file.getnframes())
    samples = np.frombuffer(data, "<i2") / 32768
    first, last = loop_of(whole)
    part = samples[first : last + 1]
    # How loud it is around each sample. It goes round, as the part does.
    bell = np.hanning(rate // STEADY)
    around = np.zeros(len(part))
    np.add.at(around, (np.arange(len(bell)) - len(bell) // 2) % len(part), bell / bell.sum())
    power = np.fft.irfft(np.fft.rfft(part**2) * np.fft.rfft(around), len(part))
    gain = np.sqrt(power.mean() / power)
    # Before that it comes nearer to the gain that the part begins with.
    before = min(first, rate // 20)
    lead = np.concatenate([np.ones(first - before), np.linspace(1, gain[0], before)])
    out = samples.copy()
    out[: last + 1] *= np.concatenate([lead, gain])
    out[last + 1 :] *= gain[-1]
    out *= min(1, PEAK / abs(out).max())
    path.write_bytes(whole.replace(data, np.round(out * 32768).astype("<i2").tobytes(), 1))


def record(font, preset, note, manner, seconds, out):
    """Has `rivet` write a note of the font, and returns the instrument it prints."""
    command = [RIVET, "sample", font, "--preset", preset, "--note", note, manner]
    command += ["--seconds", str(round(seconds, 3)), "--out", out]
    told = subprocess.run(command, capture_output=True, text=True, check=False)
    if told.returncode != 0:
        raise SystemExit(f"{preset} {note}: {told.stderr.strip()}")
    return told.stdout


def layer(font, note, seconds, folder):
    """A note as long as an effect, played faster or slower."""
    preset, key, speed, level = note
    first, last = speed if isinstance(speed, tuple) else (speed, speed)
    count = int(seconds * RATE)
    places = np.cumsum(np.geomspace(first, last, count))
    file = Path(folder) / "note.wav"
    record(font, preset, key, "--once", max(places[-1] / RATE, 0.1), file)
    with wave.open(str(file)) as opened:
        samples = np.frombuffer(opened.readframes(opened.getnframes()), "<i2") / 32768
    return np.interp(places, np.arange(len(samples)), samples, right=0) * 10 ** (level / 20)


def effect(font, notes, seconds, out):
    """Mixes the notes of an effect into a file that sounds as recorded at C4."""
    with tempfile.TemporaryDirectory() as folder:
        mix = sum(layer(font, note, seconds, folder) for note in notes)
    end = len(mix) // 3
    mix[-end:] *= np.linspace(1, 0, end)
    mix *= PEAK / abs(mix).max()
    out.parent.mkdir(exist_ok=True)
    with wave.open(str(out), "wb") as file:
        file.setparams((1, 2, RATE, 0, "NONE", None))
        file.writeframes(np.round(mix * 32767).astype("<i2").tobytes())


def make(font, game, name, seconds):
    out = ROOT / "examples" / game / "samples" / f"{name}.wav"
    pressed, release = DRUMS_PRESSED, ""
    if name in EFFECTS:
        wanted, notes = EFFECTS[name]
        effect(font, notes, seconds, out)
    else:
        preset, note, held, wanted = SOUNDS[name]
        told = record(font, preset, note, "--held" if held else "--once", seconds, out)
        release = f", release: {told.partition('release: ')[2].split()[0]}"
        if not preset.startswith("128:"):
            pressed = TUNES_PRESSED
    got = balance(out, wanted, pressed)
    if name in MANY_VOICES:
        steady(out)
    short = f", {wanted - got:.0f} dB too quiet" if wanted - got > 1 else ""
    return f"{game}/{name}: {out.stat().st_size / 1024:.0f} KB{release}{short}"


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    jobs = [(sys.argv[1], game, *sound) for game, all in GAMES.items() for sound in all.items()]
    with ThreadPoolExecutor(6) as pool:
        print("\n".join(pool.map(lambda job: make(*job), jobs)))


if __name__ == "__main__":
    main()
