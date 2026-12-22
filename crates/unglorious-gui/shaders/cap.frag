#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
#include "cap.glsl"
// Surface of a cap without the light of its lamp, which comes from board.frag.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float unit;
    float notch;     // cut at the lower left, for the ISO Enter key
    vec2 size;
    vec4 base;
    float gloss;
    float sheen;
};

void main() {
    vec2 p = qt_TexCoord0 * size;
    float foot = outline(p, 0.0, unit, notch, size), face = outline(p, 1.0, unit, notch, size);
    float cover = 1.0 - smoothstep(-0.7, 0.5, foot);
    if (cover <= 0.0) { fragColor = vec4(0.0); return; }

    float t = clamp(foot / min(foot - face, -0.001), 0.0, 1.0);
    vec2 away = outward(p, t, unit, notch, size);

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
    fragColor = vec4(colour * cover, cover) * qt_Opacity;
}
