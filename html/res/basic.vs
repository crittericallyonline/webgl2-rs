#version 300 es
in vec2 a_position;
in vec3 a_color;
uniform vec2 u_resolution;
out vec4 color;

void main() {
    vec2 clipSpace = (a_position / u_resolution) * 2.0 - 1.0;
    gl_Position = vec4(clipSpace, 0, 1);
    color = vec4(a_color, 1.0);
}