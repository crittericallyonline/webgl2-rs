import init, {main} from "../pkg/webgpu_test.js"

/**
 * @type {HTMLCanvasElement}
 */
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl2");

let shaders = [];
let programs = [];
let attribute_locations = [];
let buffers = [];
let vertex_arrays = [];

const buffer_data = (a, b, c) => gl.bufferData(a, b, c)

globalThis.webgl2 = {
    create_shader: (type = -1, source = "") => {
        var shader = gl.createShader(type);
        gl.shaderSource(shader, source);
        gl.compileShader(shader);
        var success = gl.getShaderParameter(shader, gl.COMPILE_STATUS);
        if (success) return shaders.push(shader) - 1;
        console.log(gl.getShaderInfoLog(shader));
        gl.deleteShader(shader);
    },
    create_program: (vertex_shader = -1, fragment_shader = -1) => {
        var program = gl.createProgram();
        gl.attachShader(program, shaders[vertex_shader]);
        gl.attachShader(program, shaders[fragment_shader]);
        gl.linkProgram(program);
        var success = gl.getProgramParameter(program, gl.LINK_STATUS);
        if (success) return programs.push(program) - 1;
        console.log(gl.getProgramInfoLog(program));
        gl.deleteProgram(program);
    },
    get_attribute_location: (program = -1, attr = "") => attribute_locations.push(gl.getAttribLocation(programs[program], attr)) - 1,
    create_buffer: () => buffers.push(gl.createBuffer()) - 1,
    bind_buffer: (target = -1, buffer = -1) => gl.bindBuffer(target, buffers[buffer]),
    buffer_data_f32: buffer_data,
    create_vertex_array: () => vertex_arrays.push(gl.createVertexArray()) - 1,
    bind_vertex_array: (vao) => gl.bindVertexArray(vertex_arrays[vao]),
    vertex_attrib_pointer: (attr, size, type, normalize, stride, offset) => gl.vertexAttribPointer(attr, size, type, normalize, stride, offset),
    viewport: (l, t, w, h) => gl.viewport(l, t, w, h),

    get_canvas_width: () => gl.canvas.width,
    get_canvas_height: () => gl.canvas.height,

    clear_color: (r, g, b, a) => {gl.clearColor(r, g, b, a)},
    clear: (flags) => {gl.clear(flags)},
    use_program: (program = -1) => gl.useProgram(programs[program]),
    draw_arrays: (primitive = gl.TRIANGLES, offset = 0, count = 0) => gl.drawArrays(primitive, offset, count),

    enable_vertex_attrib_array: (attr) => gl.enableVertexAttribArray(attribute_locations[attr])
}



init().then(() => {
    main();
})