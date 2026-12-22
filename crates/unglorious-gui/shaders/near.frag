#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
#include "cap.glsl"
// How much light escapes around the foot of a cap.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float unit;
    float notch;
    vec2 size;
    float margin;
};
void main() {
    vec2 p = qt_TexCoord0 * (size + 2.0 * margin) - margin;
    float foot = max(outline(p, 0.0, unit, notch, size), 0.0) / unit;
    float light = 0.78 * exp(-foot / 0.03) + 0.22 * exp(-foot / 0.09);
    fragColor = vec4(min(light, 1.0) * smoothstep(margin / unit, 0.5 * margin / unit, foot));
}
