#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
#include "cap.glsl"
// Which lamp shines on which part of a cap, and how much. The numbers are not
// colours, so nothing is smoothed here.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float unit;
    float notch;
    vec2 size;
    float lamp;      // number of the lamp
    float tinted;    // 1: the legend takes some of the light
};
void main() {
    vec2 p = qt_TexCoord0 * size;
    float foot = outline(p, 0.0, unit, notch, size), face = outline(p, 1.0, unit, notch, size);
    // The gap next to a cap belongs to it as well.
    if (foot > unit * 0.06) { fragColor = vec4(0.0); return; }
    float t = clamp(foot / min(foot - face, -0.001), 0.0, 1.0);
    vec2 away = outward(p, t, unit, notch, size);
    float onTop = smoothstep(unit * 0.035, -unit * 0.03, face);
    float low = 1.0 - t;
    float amount = (1.0 - onTop) * (0.08 + 0.95 * pow(low, 2.2)) * mix(0.75, 1.1, max(away.y, 0.0)) + onTop * 0.018;
    amount *= 1.0 - smoothstep(-0.7, 0.5, foot);
    fragColor = vec4(clamp(amount, 0.0, 1.0), lamp / 255.0, tinted, 1.0);
}
