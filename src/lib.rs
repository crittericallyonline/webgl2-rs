mod webgl2;

use wasm_bindgen::prelude::wasm_bindgen;
use webgl2::GLEnum;

const VERTEX_SHADER_SOURCE: &str =
"#version 300 es
in vec2 a_position;
in vec3 a_color;
uniform vec2 u_resolution;
out vec4 color;

void main() {
    vec2 clipSpace = (a_position / u_resolution) * 2.0 - 1.0;
    gl_Position = vec4(clipSpace, 0, 1);
    color = vec4(a_color, 1.0);
}
";
 
const FRAGMENT_SHADER_SOURCE: &str =
"#version 300 es
precision highp float;

in vec4 color;

out vec4 outColor;

void main() {
    outColor = color;
}
";


#[wasm_bindgen]
pub fn main() {
    let positions = vec![
        200.0, 300.0, 0.0, 0.0, 0.0,
        400.0, 300.0, 1.0, 0.0, 0.0,
        200.0, 400.0, 0.0, 1.0, 0.0,
        400.0, 400.0, 0.0, 0.0, 1.0,
    ];

    let program = webgl2::quick_program(VERTEX_SHADER_SOURCE, FRAGMENT_SHADER_SOURCE);
    let position_attribute_location = webgl2::get_attribute_location(program, String::from("a_position"));
    let color_attribute_location = webgl2::get_attribute_location(program, String::from("a_color"));
    let resolution_uniform_location = webgl2::get_uniform_location(program, String::from("u_resolution"));
    let position_buffer = webgl2::create_buffer();
    webgl2::bind_buffer(GLEnum::ArrayBuffer, position_buffer);
    webgl2::buffer_data_f32(
        GLEnum::ArrayBuffer,
        positions.clone(),
        GLEnum::StaticDraw
    );

    let vao = webgl2::create_vertex_array();
    webgl2::bind_vertex_array(vao);
    webgl2::enable_vertex_attrib_array(position_attribute_location);
    webgl2::enable_vertex_attrib_array(color_attribute_location);
    webgl2::vertex_attrib_pointer(position_attribute_location, 2, GLEnum::Float, false, 4 * 5, 0);
    webgl2::vertex_attrib_pointer(color_attribute_location, 3, GLEnum::Float, false, 4 * 5, 2 * 4);
    webgl2::viewport(0, 0, webgl2::get_canvas_width(), webgl2::get_canvas_height());
    webgl2::clear_color(0.0, 0.0, 0.0, 1.0);
    webgl2::clear(GLEnum::ColorBufferBit as u32);
    webgl2::use_program(program);
    webgl2::uniform2f(resolution_uniform_location, 800., 600.);
    webgl2::bind_vertex_array(vao);
    webgl2::draw_arrays(GLEnum::TriangleStrip, 0, positions.len() as u32 / 5);
}