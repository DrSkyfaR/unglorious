#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float unit;
    float notch;     // cut at the lower left, for the ISO Enter key
    float press;
    vec2 size;
    vec4 base;
    vec4 glow;
    float gloss;
    float sheen;
};

// Outline of the cap at height t: 0 at the switch, 1 at the top face.
float outline(vec2 p, float t) {
    float side = unit * mix(0.035, 0.125, t);
    float top = unit * mix(0.035, 0.07, t);
    float bottom = unit * mix(0.035, 0.19, t);
    float r = unit * mix(0.075, 0.13, t);
    vec2 a = vec2(side, top), b = vec2(size.x - side, size.y - bottom);
    if (notch <= 0.0) return box(p, (a + b) * 0.5, (b - a) * 0.5, r);
    float upper = box(p, vec2(a.x + b.x, a.y + unit - bottom) * 0.5, vec2(b.x - a.x, unit - bottom - a.y) * 0.5, r);
    vec2 c = vec2(a.x + notch, a.y);
    return min(upper, box(p, (c + b) * 0.5, (b - c) * 0.5, r));
}

void main() {
    vec2 p = qt_TexCoord0 * size;
    float foot = outline(p, 0.0), face = outline(p, 1.0);
    float cover = 1.0 - smoothstep(-0.7, 0.5, foot);
    if (cover <= 0.0) { fragColor = vec4(0.0); return; }

    float t = clamp(foot / min(foot - face, -0.001), 0.0, 1.0);
    vec2 e = vec2(0.75, 0.0);
    vec2 away = vec2(outline(p + e.xy, t) - outline(p - e.xy, t), outline(p + e.yx, t) - outline(p - e.yx, t));
    away /= max(length(away), 0.001);

    // Side walls are steep, the top is a shallow dish curved from left to right.
    vec2 q = (p - size * vec2(0.5, 0.44)) / (size * 0.5);
    vec3 wall = normalize(vec3(away * 1.25, 0.62));
    vec3 dish = normalize(vec3(-q.x * 0.30, -q.y * 0.07 - 0.03, 1.0));
    float onTop = smoothstep(unit * 0.035, -unit * 0.03, face);
    vec3 n = normalize(mix(wall, dish, onTop));

    float grain = noise(p * 1.9) * 0.6 + hash(floor(p * 1.7)) * 0.4 - 0.5;
    n = normalize(n + vec3(grain * 0.05, grain * 0.04, 0.0));
    vec3 lamp = normalize(LAMP);
    float diffuse = max(dot(n, lamp), 0.0);
    vec3 halfway = normalize(lamp + vec3(0.0, 0.0, 1.0));
    float spec = pow(max(dot(n, halfway), 0.0), 26.0) * gloss;

    vec3 colour = base.rgb * (0.30 + 0.92 * diffuse) + spec;
    colour *= 1.0 + grain * 0.07;
    // Worn-soft edge between wall and top catches the lamp at the back.
    float edge = exp(-pow(face / (unit * 0.022), 2.0));
    colour += edge * (0.35 * max(-away.y, 0.0) + 0.14 * max(-away.x, 0.0) + 0.02) * sheen;
    // The foot sits in the dark, unless its LED is on.
    float low = 1.0 - t;
    colour *= mix(1.0, 0.45, low * low * (1.0 - onTop));
    float lit = 1.0 - onTop; // QML multiplies glow.rgb by its alpha
    colour += glow.rgb * lit * (0.08 + 0.95 * pow(low, 2.2)) * mix(0.75, 1.1, max(away.y, 0.0));
    colour += glow.rgb * onTop * 0.018;
    fragColor = vec4(colour * cover, cover) * qt_Opacity;
}
