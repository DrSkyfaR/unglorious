#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 along;   // one step in texture coordinates
};
layout(binding = 1) uniform sampler2D source;
void main() {
    vec4 sum = texture(source, qt_TexCoord0);
    float weights = 1.0;
    for (int i = 1; i <= 14; i++) {
        float weight = exp(-float(i * i) / 60.0);
        sum += weight * (texture(source, qt_TexCoord0 + along * float(i)) + texture(source, qt_TexCoord0 - along * float(i)));
        weights += 2.0 * weight;
    }
    fragColor = sum / weights;
}
