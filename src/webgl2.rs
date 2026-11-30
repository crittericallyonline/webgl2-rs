use wasm_bindgen::prelude::wasm_bindgen;

macro_rules! webgpu_bindings {
    ($(pub fn $name:ident($($arg:ident: $arg_ty:ty),* $(,)?) $(-> $ret:ty)?;)*) => {
        #[wasm_bindgen]
        extern "C" {
            $(
                #[allow(unused)]
                #[wasm_bindgen(js_namespace = webgl2)]
                pub fn $name($($arg: $arg_ty),*) $(-> $ret)?;
            )*
        }
    };
}

#[wasm_bindgen]
pub enum GLEnum {
    DepthBufferBit = 0x100,
    StencilBufferBit = 0x400,
    ColorBufferBit = 0x4000,
    Triangles = 0x4,
    TriangleStrip = 0x5,
    TriangleFan = 0x6,
    Float = 0x1406,
    ArrayBuffer = 0x8892,
    FragmentShader = 0x8B30,
    VertexShader = 0x8B31,
    StaticDraw = 0x88E4,
    ElementArrayBuffer = 0x8893,
}

pub type WebGL2Shader = u32;
pub type WebGL2Program = u32;
pub type WebGL2Buffer = u32;
pub type WebGL2VertexArray = u32;
pub type WebGL2AttributeLocation = u32;
pub type WebGL2UniformLocation = u32;

webgpu_bindings! {
    pub fn create_buffer() -> WebGL2Buffer;
    pub fn bind_buffer(buffer_type: GLEnum, buffer: WebGL2Buffer);
    pub fn buffer_data_f32(buffer_type: GLEnum, data: Vec<f32>, draw: GLEnum);
    pub fn create_vertex_array() -> WebGL2VertexArray;
    pub fn bind_vertex_array(vao: WebGL2VertexArray);

    pub fn get_attribute_location(program: WebGL2Program, attr: String) -> WebGL2AttributeLocation;
    pub fn get_uniform_location(program: WebGL2Program, uniform: String) -> WebGL2UniformLocation;

    pub fn vertex_attrib_pointer(attr: WebGL2AttributeLocation, size: u32, data_type: GLEnum, normalize: bool, stride: u32, offset: u32);
    pub fn viewport(x: i32, y: i32, w: i32, h: i32);

    pub fn get_canvas_width() -> i32;
    pub fn get_canvas_height() -> i32;

    pub fn clear_color(r: f32, g: f32, b: f32, a: f32);
    pub fn clear(flags: u32);
    pub fn enable_vertex_attrib_array(attr: WebGL2AttributeLocation);
    pub fn use_program(program: WebGL2Program);
    pub fn draw_arrays(primitive: GLEnum, offset: u32, count: u32);

    pub fn create_shader(shader_type: GLEnum, source: String) -> WebGL2Shader;
    pub fn delete_shader(shader: WebGL2Shader);
    pub fn create_program(vertex: WebGL2Shader, fragment: WebGL2Shader) -> WebGL2Program;
    
    pub fn uniform1f(uniform: WebGL2UniformLocation, x: f32);
    pub fn uniform2f(uniform: WebGL2UniformLocation, x: f32, y: f32);
    pub fn uniform3f(uniform: WebGL2UniformLocation, x: f32, y: f32, z: f32);
    pub fn uniform4f(uniform: WebGL2UniformLocation, x: f32, y: f32, z: f32, w: f32);

    pub fn uniform1i(uniform: WebGL2UniformLocation, x: i32);
    pub fn uniform2i(uniform: WebGL2UniformLocation, x: i32, y: i32);
    pub fn uniform3i(uniform: WebGL2UniformLocation, x: i32, y: i32, z: i32);
    pub fn uniform4i(uniform: WebGL2UniformLocation, x: i32, y: i32, z: i32, w: i32);

    pub fn fetch(url: String) -> String;
}


pub fn quick_program(vertex_source: &str, fragment_source: &str) -> WebGL2Program {
    let vertex = create_shader(GLEnum::VertexShader, vertex_source.to_string());
    let fragment = create_shader(GLEnum::FragmentShader, fragment_source.to_string());
    let program = create_program(vertex, fragment);

    delete_shader(vertex);
    delete_shader(fragment);

    return program;
}