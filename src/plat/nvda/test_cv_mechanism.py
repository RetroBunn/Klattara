"""Checks the NVDA driver's [:cv] command against the real engine.

Most voice settings have no function of their own in the library, so before
each piece of text the driver sends one [:cv] command that sets them all, from
its VOICE_DEFAULTS and VOICE_EXTRA_DEFAULTS tables. Those tables are read here
from the driver's source, since the driver imports NVDA and can't be imported
on its own. For each voice, Steve, Brittany, Gary, David and Taylor:

 1. The command on its own returns OK and makes no audio.
 2. With the voice's own flutter, the driver's values speak exactly as the
    voice itself does, sample for sample: the tables are exact.
 3. With flutter at 0, as the driver starts, the speech is just as long but
    not the same: flutter goes off without breaking anything.
 4. Switching to the other model of the vocal tract changes the speech.

Build the library first, as src/plat/nvda/build.py does. On Windows this
loads target/release/klattara.dll, or with 32-bit Python the add-on's
32-bit DLL, built for Windows 7, in target/i686-win7-windows-msvc/release;
elsewhere, libklattara.so or libklattara.dylib in target/release, from
cargo build --release.
"""
import ast
import ctypes
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DRIVER = ROOT / "src" / "plat" / "nvda" / "addon" / "synthDrivers" / "klattara" / "__init__.py"
if sys.platform == "win32":
    BUILD = "release" if ctypes.sizeof(ctypes.c_void_p) == 8 else "i686-win7-windows-msvc/release"
    LIB = ROOT / "target" / BUILD / "klattara.dll"
else:
    LIB = ROOT / "target" / "release" / ("libklattara.dylib" if sys.platform == "darwin" else "libklattara.so")
TEXT = b"Hello, world. This is a test of the Klattara voice."
KLATTARA_MALE, KLATTARA_FEMALE = 0, 1


def driver_tables(*names):
    """The driver's tables of these names, read from its source."""
    found = {}
    for node in ast.parse(DRIVER.read_text(encoding="utf-8")).body:
        if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name) and node.targets[0].id in names:
            found[node.targets[0].id] = ast.literal_eval(node.value)
    return [found[name] for name in names]


# VOICE_DEFAULTS: head size, roughness, breathiness, open quotient,
# smoothness, baseline fall, hat rise, stress rise, quickness, lax
# breathiness, and whether the female vocal tract is used.
VOICE_DEFAULTS, VOICE_EXTRA_DEFAULTS, EXTRA_SETTINGS, AUTOMATIC_CODES = driver_tables(
    "VOICE_DEFAULTS", "VOICE_EXTRA_DEFAULTS", "EXTRA_SETTINGS", "AUTOMATIC_CODES"
)
# Each voice's own flutter, from src/engine/src/voicedefs.rs. The driver's
# tables have none: it keeps flutter off until the user turns it up.
FLUTTER = [25, 25, 25, 60, 25]

lib = ctypes.CDLL(str(LIB))
CB = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_void_p, ctypes.POINTER(ctypes.c_int16), ctypes.c_int)


def collect(user, samples, count):
    out = ctypes.cast(user, ctypes.POINTER(ctypes.py_object)).contents.value
    out.extend(samples[:count])
    return 0


lib.klattara_create.argtypes = [ctypes.c_int]
lib.klattara_create.restype = ctypes.c_void_p
lib.klattara_destroy.argtypes = [ctypes.c_void_p]
for name in ("set_voice", "set_gender"):
    f = getattr(lib, f"klattara_{name}")
    f.argtypes = [ctypes.c_void_p, ctypes.c_int]
    f.restype = ctypes.c_int
lib.klattara_speak.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int, CB, ctypes.c_void_p]
lib.klattara_speak.restype = ctypes.c_int


def speak(engine, data, reading=0):
    audio = []
    box = ctypes.py_object(audio)
    cb = CB(collect)
    rc = lib.klattara_speak(engine, data, reading, cb, ctypes.byref(box))
    return rc, audio


def cv_command(voice, flutter):
    """The [:cv] command the driver sends for a voice's own values, as its
    _say makes it, with this flutter."""
    hs, rg, br, oq, sm, fa, ha, st, qk, lx, _female = VOICE_DEFAULTS[voice]
    extra = []
    for (_id, code, _label, low, _high, _step), value in zip(EXTRA_SETTINGS, VOICE_EXTRA_DEFAULTS[voice]):
        if code in AUTOMATIC_CODES and value < low:
            continue  # automatic: the engine's own
        extra.append(f"{code} {value}")
    return (
        f"[:cv hs {hs} rg {rg} br {br} oq {oq} sm {sm} fl {flutter} "
        f"fa {fa} ha {ha} st {st} qk {qk} lx {lx} {' '.join(extra)}]"
    ).encode()


failures = []
assert len(FLUTTER) == len(VOICE_DEFAULTS) == len(VOICE_EXTRA_DEFAULTS), "a voice was added: update FLUTTER"
for voice in range(len(VOICE_DEFAULTS)):
    female = VOICE_DEFAULTS[voice][10]
    engine = lib.klattara_create(22050)
    assert lib.klattara_set_voice(engine, voice) == 0
    rc, stock = speak(engine, TEXT)
    assert rc == 0, f"voice {voice}: stock speak failed {rc}"

    # 1. Command-only speak: no audio, OK. The driver sets the vocal tract
    # just before it, as here.
    assert lib.klattara_set_gender(engine, KLATTARA_FEMALE if female else KLATTARA_MALE) == 0
    rc, empty = speak(engine, cv_command(voice, FLUTTER[voice]))
    assert rc == 0 and empty == [], f"voice {voice}: command-only speak gave {rc}, {len(empty)} samples"

    # 2. Defaults row (own flutter) == stock, byte for byte.
    rc, with_defaults = speak(engine, TEXT)
    assert rc == 0
    if with_defaults != stock:
        failures.append(f"voice {voice}: defaults row does NOT match stock "
                        f"({len(with_defaults)} vs {len(stock)} samples)")

    # 3. Same row, flutter off: same length, different samples.
    rc, no_flutter = speak(engine, cv_command(voice, 0))
    assert rc == 0 and no_flutter == []
    rc, fl0 = speak(engine, TEXT)
    assert rc == 0
    if len(fl0) != len(stock):
        failures.append(f"voice {voice}: fl 0 changed length ({len(fl0)} vs {len(stock)})")
    if fl0 == stock:
        failures.append(f"voice {voice}: fl 0 render is identical to stock -- flutter did not change")

    # 4. Gender flip changes the render.
    lib.klattara_set_gender(engine, KLATTARA_MALE if female else KLATTARA_FEMALE)
    rc, flipped = speak(engine, TEXT)
    assert rc == 0
    if flipped == fl0:
        failures.append(f"voice {voice}: gender flip did not change the render")
    lib.klattara_destroy(engine)
    print(f"voice {voice}: stock {len(stock)} samples, fl0 differs={fl0 != stock}, "
          f"gender-flip differs={flipped != fl0}")

print("FAILURES:" if failures else "ALL CHECKS PASSED")
for f in failures:
    print(" -", f)
raise SystemExit(1 if failures else 0)
