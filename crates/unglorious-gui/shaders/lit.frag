#version 440
// Small picture of all lamps. It is enlarged and blurred later.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
};
layout(binding = 1) uniform sampler2D cells; // green: number of the lamp / 255
layout(binding = 2) uniform sampler2D lamps;
void main() {
    vec4 cell = texture(cells, qt_TexCoord0);
    float number = floor(cell.g * 255.0 + 0.5);
    fragColor = cell.a > 0.5 ? texture(lamps, vec2((number + 0.5) / 128.0, 0.5)) : vec4(0.0);
}
