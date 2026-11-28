// The tuner's display in the Max for Live device, drawn by a v8ui.
// It is embedded in the .amxd by build_device.py; edit it here, then rebuild the device.
//
// Messages from tuner~:
//   note <midi> <cents> <Hz>   a note is playing
//   none                       no clear note
//   level <dBFS>               the input level
//   strings <midi>...          the open strings of the tuning (none for chromatic)

autowatch = 1;
inlets = 1;
outlets = 0;

mgraphics.init();
mgraphics.relative_coords = 0;
mgraphics.autofill = 0;

var NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var IN_TUNE_CENTS = 2;
var HOLD_MS = 1500;
var STROBE_PX_PER_CENT = 6;

var GREEN = [0.30, 0.85, 0.39, 1];
var AMBER = [1.0, 0.69, 0.18, 1];
var RED = [1.0, 0.35, 0.31, 1];
var BG = [0.07, 0.07, 0.07, 1];
var PANEL = [0.12, 0.12, 0.12, 1];
var DIM = [0.40, 0.40, 0.40, 1];

var target = -1;     // the note being tuned to, as MIDI
var cents = 0;       // the latest reading
var shown = 0;       // smoothed cents, so the needle glides
var freq = 0;
var live = false;
var lastSeen = -Infinity;
var openStrings = [];
var levelDb = -100;
var strobeOffset = 0;
var lastPaint = Date.now();

function note(midi, c, hz) {
    var now = Date.now();
    if (midi !== target || now - lastSeen > HOLD_MS) {
        // A new note: jump straight to it instead of sweeping across the scale.
        shown = c;
    }
    target = midi;
    cents = c;
    freq = hz;
    live = true;
    lastSeen = now;
    mgraphics.redraw();
}

function none() {
    live = false;
    mgraphics.redraw();
}

function level(db) {
    levelDb = db;
}

function strings() {
    openStrings = arrayfromargs(arguments);
    mgraphics.redraw();
}

function centsColor(c) {
    var a = Math.abs(c);
    if (a <= IN_TUNE_CENTS) return GREEN;
    if (a <= 15) return AMBER;
    return RED;
}

function faded(color, amount) {
    return [color[0], color[1], color[2], color[3] * amount];
}

function noteName(midi) {
    return NAMES[((midi % 12) + 12) % 12] + (Math.floor(midi / 12) - 1);
}

function roundRect(x, y, w, h, r, color) {
    mgraphics.set_source_rgba(color);
    mgraphics.rectangle_rounded(x, y, w, h, r, r);
    mgraphics.fill();
}

function text(str, x, y, size, color, align, bold) {
    mgraphics.select_font_face(bold ? "Ableton Sans Bold" : "Ableton Sans Medium");
    mgraphics.set_font_size(size);
    var m = mgraphics.text_measure(str);
    var left = align === "center" ? x - m[0] / 2 : align === "right" ? x - m[0] : x;
    mgraphics.set_source_rgba(color);
    mgraphics.move_to(left, y);
    mgraphics.show_text(str);
    return m[0];
}

function paint() {
    var size = mgraphics.size;
    var w = size[0];
    var h = size[1];
    var now = Date.now();
    var dt = Math.min((now - lastPaint) / 1000, 0.1);
    lastPaint = now;

    var showing = target >= 0 && now - lastSeen <= HOLD_MS;
    if (live) {
        shown += (cents - shown) * (1 - Math.exp(-dt * 14));
        strobeOffset += Math.max(-50, Math.min(50, shown)) * STROBE_PX_PER_CENT * dt;
    }
    var fade = live ? 1 : 0.45;

    roundRect(0, 0, w, h, 4, BG);

    // Note, cents and frequency.
    var top = 4;
    if (showing) {
        var color = faded(centsColor(shown), fade);
        var letter = NAMES[((target % 12) + 12) % 12];
        var lw = text(letter, w / 2, top + 34, 36, color, "center", true);
        text(String(Math.floor(target / 12) - 1), w / 2 + lw / 2 + 2, top + 34, 14, color, "left", true);
        text((shown >= 0 ? "+" : "") + shown.toFixed(1) + " ct", 8, top + 24, 13, color, "left", true);
        text(freq.toFixed(2) + " Hz", w - 8, top + 24, 12, faded([0.6, 0.6, 0.6, 1], fade), "right", false);
    } else {
        text("Play a string", w / 2, top + 26, 14, DIM, "center", false);
    }

    // The needle scale, from 50 cents flat to 50 cents sharp.
    var ny = 44, nh = 26, pad = 10;
    roundRect(4, ny, w - 8, nh, 4, PANEL);
    var x0 = 4 + pad, x1 = w - 4 - pad;
    function xFor(c) { return x0 + (c + 50) / 100 * (x1 - x0); }
    roundRect(xFor(-IN_TUNE_CENTS), ny + 3, xFor(IN_TUNE_CENTS) - xFor(-IN_TUNE_CENTS), nh - 6, 2, faded(GREEN, 0.2));
    for (var c = -50; c <= 50; c += 5) {
        var major = c % 25 === 0;
        var tx = xFor(c);
        mgraphics.set_source_rgba(major ? [0.6, 0.6, 0.6, 1] : [0.32, 0.32, 0.32, 1]);
        mgraphics.set_line_width(c === 0 ? 2 : 1);
        mgraphics.move_to(tx, ny + nh - 3 - (major ? 9 : 5));
        mgraphics.line_to(tx, ny + nh - 3);
        mgraphics.stroke();
    }
    if (showing) {
        var nx = xFor(Math.max(-50, Math.min(50, shown)));
        var ncolor = faded(centsColor(shown), fade);
        mgraphics.set_source_rgba(ncolor);
        mgraphics.set_line_width(3);
        mgraphics.move_to(nx, ny + 2);
        mgraphics.line_to(nx, ny + nh - 2);
        mgraphics.stroke();
    }

    // The strobe: stripes drift right when sharp, left when flat, and stand still in tune.
    var sy = ny + nh + 4, sh = 14;
    roundRect(4, sy, w - 8, sh, 4, PANEL);
    if (showing) {
        var period = 22, stripe = period / 2;
        var shift = ((strobeOffset % period) + period) % period;
        var scolor = live ? faded(centsColor(shown), 0.85) : DIM;
        for (var x = 4 - period + shift; x < w - 4; x += period) {
            var left = Math.max(x, 7), right = Math.min(x + stripe, w - 7);
            if (right > left) roundRect(left, sy + 3, right - left, sh - 6, 1.5, scolor);
        }
    }

    // The open strings of the tuning, with the one being tuned lit up.
    var ry = sy + sh + 4, rh = h - ry - 6;
    if (openStrings.length === 0) {
        text("Chromatic: reads the nearest note", w / 2, ry + rh / 2 + 4, 11, DIM, "center", false);
    } else {
        var gap = 4, n = openStrings.length;
        var cw = Math.min((w - 8 - gap * (n - 1)) / n, 52);
        var total = cw * n + gap * (n - 1);
        var cx = (w - total) / 2;
        for (var i = 0; i < n; i++) {
            var active = showing && openStrings[i] === target;
            roundRect(cx, ry, cw, rh, 3, active ? [0.24, 0.24, 0.24, 1] : PANEL);
            text(noteName(openStrings[i]), cx + cw / 2, ry + rh / 2 + 4, 11,
                active ? [1, 1, 1, 1] : [0.55, 0.55, 0.55, 1], "center", true);
            cx += cw + gap;
        }
    }

    // A thin input level meter along the bottom edge.
    var amount = Math.max(0, Math.min(1, (levelDb + 60) / 60));
    roundRect(4, h - 4, (w - 8) * amount, 2, 1, levelDb > -3 ? RED : [0.43, 0.43, 0.43, 1]);
}
