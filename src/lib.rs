mod webgl2;

use wasm_bindgen::prelude::wasm_bindgen;
use webgl2::GLEnum;

use crate::webgl2::{get_canvas_height, get_canvas_width};

const VERTEX_SHADER_SOURCE: &str =
"#version 300 es
in vec4 a_position;

void main() {
    gl_Position = a_position;
}
";
 
const FRAGMENT_SHADER_SOURCE: &str =
"#version 300 es
precision highp float;
out vec4 outColor;
void main() {
    outColor = vec4(1, 0, 0.5, 1);
}
";


#[wasm_bindgen]
pub fn main() {

    let positions = vec![
        0.0, 0.0,
        0.0, 0.5,
        0.7, 0.0
    ];

    let vertex = webgl2::create_shader(GLEnum::VertexShader, VERTEX_SHADER_SOURCE.to_string());
    let fragment = webgl2::create_shader(GLEnum::FragmentShader, FRAGMENT_SHADER_SOURCE.to_string());
    let program = webgl2::create_program(vertex, fragment);
    let position_attribute_location = webgl2::get_attribute_location(program, String::from("a_position"));
    let position_buffer = webgl2::create_buffer();
    webgl2::bind_buffer(GLEnum::ArrayBuffer, position_buffer);
    
    webgl2::buffer_data_f32(
        GLEnum::ArrayBuffer,
        positions,
        GLEnum::StaticDraw
    );
    let vao = webgl2::create_vertex_array();
    webgl2::bind_vertex_array(vao);
    webgl2::enable_vertex_attrib_array(position_attribute_location);
    webgl2::vertex_attrib_pointer(position_attribute_location, 2, GLEnum::Float, false, 0, 0);
    webgl2::viewport(0, 0, get_canvas_width(), get_canvas_height());
    webgl2::clear_color(0.0, 0.0, 0.0, 1.0);
    webgl2::clear(GLEnum::ColorBufferBit as u32);
    webgl2::use_program(program);
    webgl2::bind_vertex_array(vao);
    webgl2::draw_arrays(GLEnum::Triangles, 0, 3);
}