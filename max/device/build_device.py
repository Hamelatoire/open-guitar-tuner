"""Writes the Open Guitar Tuner Max for Live device (Open Guitar Tuner.amxd) from this script and display.js.

The device is generated rather than saved from Max so that it can be reviewed and changed as
text. Run it after editing either file:

    python max/device/build_device.py

Signal flow: Live's audio passes straight through (and can be muted), while a mono sum goes to
the tuner~ external. A qmetro bangs tuner~ about 60 times a second; tuner~ answers with
messages that the embedded v8ui display draws.
"""

import json
import struct
from pathlib import Path

HERE = Path(__file__).parent
OUTPUT = HERE / "Open Guitar Tuner.amxd"

# Must match Tuning::ALL in core/src/notes.rs, in order.
TUNINGS = [
    "Chromatic",
    "Guitar: Standard",
    "Guitar: Half step down",
    "Guitar: Drop D",
    "Guitar: DADGAD",
    "Guitar: Open G",
    "Guitar: 7-string",
    "Bass: 4-string",
    "Bass: 5-string",
    "Bass: Drop D",
]
DEFAULT_TUNING = 1

WIDTH = 380
HEIGHT = 169
FONT = "Ableton Sans Medium"

boxes = []
lines = []


def box(id, maxclass, rect, inlets, outlets, outlettype=None, **attrs):
    b = {
        "id": id,
        "maxclass": maxclass,
        "numinlets": inlets,
        "numoutlets": outlets,
        "patching_rect": rect,
    }
    if outlettype is not None:
        b["outlettype"] = outlettype
    b.update(attrs)
    boxes.append({"box": b})
    return id


def obj(id, text, rect, inlets, outlets, outlettype=None, **attrs):
    return box(id, "newobj", rect, inlets, outlets, outlettype, text=text,
               fontname=FONT, fontsize=10.0, **attrs)


def connect(src, outlet, dst, inlet):
    lines.append({"patchline": {"source": [src, outlet], "destination": [dst, inlet]}})


def presented(rect):
    return {"presentation": 1, "presentation_rect": rect}


def live_param(longname, shortname, ptype, initial, **valueof):
    valueof.update({
        "parameter_longname": longname,
        "parameter_shortname": shortname,
        "parameter_type": ptype,
        "parameter_initial": [initial],
        "parameter_initial_enable": 1,
    })
    return {
        "parameter_enable": 1,
        "varname": longname,
        "saved_attribute_attributes": {"valueof": valueof},
    }


# Audio in, a mute on each channel, audio out.
plugin = obj("obj-plugin", "plugin~", [30, 20, 60, 22], 2, 2, ["signal", "signal"])
mute_l = obj("obj-mute-l", "*~ 1.", [30, 300, 40, 22], 2, 1, ["signal"])
mute_r = obj("obj-mute-r", "*~ 1.", [100, 300, 40, 22], 2, 1, ["signal"])
plugout = obj("obj-plugout", "plugout~", [30, 340, 60, 22], 2, 2, ["signal", "signal"])
connect(plugin, 0, mute_l, 0)
connect(plugin, 1, mute_r, 0)
connect(mute_l, 0, plugout, 0)
connect(mute_r, 0, plugout, 1)

# The tuner listens before the mute, so muting the output doesn't silence it.
mix = obj("obj-mix", "+~", [200, 60, 30, 22], 2, 1, ["signal"])
half = obj("obj-half", "*~ 0.5", [200, 90, 45, 22], 2, 1, ["signal"])
tuner = obj("obj-tuner", f"tuner~ @reference 440 @tuning {DEFAULT_TUNING}",
            [200, 160, 190, 22], 1, 1, [""])
connect(plugin, 0, mix, 0)
connect(plugin, 1, mix, 1)
connect(mix, 0, half, 0)
connect(half, 0, tuner, 0)

# Ask tuner~ for a reading about 60 times a second while the device is on.
device = obj("obj-device", "live.thisdevice", [420, 20, 90, 22], 1, 3, ["bang", "int", "int"])
start = box("obj-start", "message", [420, 50, 30, 22], 2, 1, [""], text="1",
            fontname=FONT, fontsize=10.0)
metro = obj("obj-metro", "qmetro 16", [420, 80, 65, 22], 2, 1, ["bang"])
connect(device, 0, start, 0)
connect(start, 0, metro, 0)
connect(device, 1, metro, 0)
connect(metro, 0, tuner, 0)

# The display, with its script embedded so the device needs no separate .js file.
script = (HERE / "display.js").read_text(encoding="utf-8")
display = box(
    "obj-display", "v8ui", [200, 220, WIDTH, 140], 1, 1, [""],
    filename="display.js",
    parameter_enable=0,
    textfile={"text": script, "filename": "display.js", "flags": 0, "embed": 1, "autowatch": 1},
    **presented([0, 0, WIDTH, 140]),
)
connect(tuner, 0, display, 0)

# Controls along the bottom. Each is a Live parameter, so it is saved with the Live Set and
# can be automated or mapped.
controls_y = 146
menu = box(
    "obj-tuning", "live.menu", [420, 160, 150, 15], 1, 3, ["", "", "float"],
    fontname=FONT, fontsize=10.0,
    **presented([4, controls_y, 150, 17]),
    **live_param("Tuning", "Tuning", 2, DEFAULT_TUNING,
                 parameter_enum=TUNINGS, parameter_mmax=len(TUNINGS) - 1),
)
set_tuning = obj("obj-set-tuning", "prepend tuning", [420, 190, 85, 22], 1, 1, [""])
connect(menu, 0, set_tuning, 0)
connect(set_tuning, 0, tuner, 0)

reference_label = box("obj-reference-label", "comment", [600, 130, 30, 18], 1, 0,
                      text="A4", fontname=FONT, fontsize=10.0,
                      textcolor=[0.6, 0.6, 0.6, 1.0],
                      **presented([166, controls_y + 1, 22, 17]))
reference = box(
    "obj-reference", "live.numbox", [600, 160, 50, 15], 1, 2, ["", "float"],
    fontname=FONT, fontsize=10.0,
    **presented([186, controls_y, 56, 17]),
    **live_param("Reference", "A4", 1, 440,
                 parameter_mmin=415, parameter_mmax=466, parameter_unitstyle=3),
)
set_reference = obj("obj-set-reference", "prepend reference", [600, 190, 100, 22], 1, 1, [""])
connect(reference, 0, set_reference, 0)
connect(set_reference, 0, tuner, 0)

mute = box(
    "obj-mute", "live.text", [720, 160, 44, 15], 1, 2, ["", ""],
    text="Mute", texton="Muted", fontname=FONT, fontsize=10.0,
    **presented([WIDTH - 60, controls_y, 56, 17]),
    **live_param("Mute", "Mute", 2, 0, parameter_enum=["off", "on"], parameter_mmax=1),
)
invert = obj("obj-invert", "!- 1.", [720, 190, 40, 22], 2, 1, ["float"])
connect(mute, 0, invert, 0)
connect(invert, 0, mute_l, 1)
connect(invert, 0, mute_r, 1)

patcher = {
    "patcher": {
        "fileversion": 1,
        "appversion": {"major": 9, "minor": 0, "revision": 5, "architecture": "x64",
                       "modernui": 1},
        "classnamespace": "box",
        "rect": [100.0, 100.0, 900.0, 420.0],
        "openrect": [0.0, 0.0, float(WIDTH), float(HEIGHT)],
        "openinpresentation": 1,
        "default_fontsize": 10.0,
        "default_fontface": 0,
        "default_fontname": FONT,
        "gridonopen": 1,
        "gridsize": [8.0, 8.0],
        "gridsnaponopen": 1,
        "objectsnaponopen": 1,
        "statusbarvisible": 2,
        "toolbarvisible": 1,
        "devicewidth": float(WIDTH),
        "description": "A guitar and bass tuner with a strobe display.",
        "digest": "",
        "tags": "",
        "style": "",
        "subpatcher_template": "",
        "title": "Open Guitar Tuner",
        "boxes": boxes,
        "lines": lines,
        "dependency_cache": [],
        "latency": 0,
        "project": {"version": 1, "creationdate": 3590052493, "modificationdate": 3590052493,
                    "viewrect": [0.0, 0.0, 300.0, 500.0], "autoorganize": 1,
                    "hideprojectwindow": 1, "showdependencies": 1, "autolocalize": 0,
                    "contents": {"patchers": {}}, "layout": {}, "searchpath": {},
                    "detailsvisible": 0, "amxdtype": 1633771873, "readonly": 0,
                    "devpathtype": 0, "devpath": ".", "sortmode": 0, "viewmode": 0,
                    "includepackages": 0},
        "autosave": 0,
    }
}

# An .amxd is a small header followed by the patcher JSON. "aaaa" marks an audio effect.
body = (json.dumps(patcher, indent="\t") + "\n").encode("utf-8") + b"\0"
header = (b"ampf" + struct.pack("<I", 4) + b"aaaa"
          + b"meta" + struct.pack("<I", 4) + struct.pack("<I", 0)
          + b"ptch" + struct.pack("<I", len(body)))
OUTPUT.write_bytes(header + body)
print(f"Wrote {OUTPUT}")
