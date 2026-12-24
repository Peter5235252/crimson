#version 450
layout(push_constant) uniform PC { vec2 view; } pc;
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec2 a_uv;
layout(location = 2) in vec4 a_color;
layout(location = 0) out vec2 v_uv;
layout(location = 1) out vec4 v_color;
void main() {
    vec2 ndc = vec2((a_pos.x / pc.view.x) * 2.0 - 1.0, (a_pos.y / pc.view.y) * 2.0 - 1.0);
    gl_Position = vec4(ndc, 0.0, 1.0);
    v_uv = a_uv;
    v_color = a_color;
}
