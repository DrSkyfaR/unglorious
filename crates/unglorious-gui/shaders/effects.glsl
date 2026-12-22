// Approximate previews. The real animation runs in the keyboard.
// Numbers of the effects as in gmmk-proto.
const float TURN = 6.2831853;

float wave(float v) { return 0.5 + 0.5 * cos(TURN * v); }
float chance(float v) { return fract(sin(v * 127.1) * 43758.5453); }

vec3 hue(float h) {
    vec3 p = abs(fract(h + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0);
    return mix(vec3(1.0), clamp(p - 1.0, 0.0, 1.0), 0.9);
}

float bump(float v) { return exp(-v * v); }

// `p` in key units, `t` in turns. Returns hue and strength, both 0 to 1.
vec2 effect(int id, vec2 p, float t) {
    float x = p.x, y = p.y;
    vec2 d = vec2(x - 8.1, (y - 3.1) * 1.3);
    float r = length(d);
    float turn = atan(d.y, d.x) / TURN;
    if (id == 0) return vec2(0.0);
    if (id == 1) return vec2(fract(x / 17.0 + y / 30.0 - t * 0.6), 1.0);
    if (id == 2) return vec2(fract(x / 17.0 - t), 0.15 + 0.85 * wave(x / 11.0 - t));
    if (id == 3) return vec2(fract(y / 9.0 + x / 40.0 - t), 0.15 + 0.85 * wave(y / 6.0 + x / 30.0 - t));
    if (id == 4) return vec2(fract(turn + r / 14.0 - t), 0.15 + 0.85 * wave(turn + r / 14.0 - t));
    if (id == 5) return vec2(0.2 + 0.18 * sin(x * 0.7 + t * 6.0) * cos(y + t * 4.0), 1.0);
    if (id == 6) return vec2(0.0, 0.08 + 0.92 * wave(t));
    if (id == 7) return vec2(x / 17.0, 1.0);
    if (id == 8) return vec2(fract(r / 10.0 - t), pow(wave(r / 6.0 - t), 2.0));
    if (id == 11 || id == 12) {
        float column = floor(x * (id == 11 ? 1.0 : 0.6));
        return vec2(0.36, pow(1.0 - fract(t * 1.3 + chance(column + 3.0) - y / 8.0), 2.0));
    }
    if (id == 13) return vec2(fract(t * 0.5), 1.0);
    if (id == 14) {
        float beat = max(pow(wave(t * 1.4), 6.0), 0.7 * pow(wave(t * 1.4 - 0.22), 8.0));
        return vec2(0.97, max(0.08, beat) * max(0.2, 1.0 - r / 11.0));
    }
    if (id == 15) {
        float on = chance(floor(x) * 7.0 + floor(y) * 13.0 + floor(t * 4.0));
        return vec2(chance(floor(x) + floor(t * 3.0)), on > 0.5 ? 1.0 : 0.06);
    }
    if (id == 17) return vec2(fract(t * 0.3), bump((x - 16.0 * abs(2.0 * fract(t * 0.7) - 1.0)) / 2.2));
    if (id == 16) {
        // Gathers in the middle, then shoots out to both sides.
        float phase = fract(t * 0.6), out1 = max(phase - 0.45, 0.0) * 22.0;
        float ball = bump(r / (0.6 + phase * 2.0)) * step(phase, 0.45);
        float beam = phase > 0.45 ? exp(-abs(abs(d.x) - out1) / 2.0) * bump(d.y / 2.6) : 0.0;
        return vec2(0.55, max(ball, beam));
    }
    // Trace, fast trace and surmount: a head with a tail.
    float speed = id == 9 ? 0.6 : 1.1;
    float behind = fract(t * speed) * 20.0 - 2.0 - x - (id == 18 ? y : 0.0);
    return vec2(fract(x / 17.0), behind > 0.0 ? exp(-behind / 4.0) : 0.0);
}

// Colour of a lamp, multiplied by its alpha.
vec4 lampColour(int id, vec2 p, float t, vec3 colour, bool many) {
    vec2 s = effect(id, p, t);
    return vec4((many ? hue(s.x) : colour) * s.y, s.y);
}
