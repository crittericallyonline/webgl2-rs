import init, {main} from "./webgl2.js"

/**
 * @type {HTMLCanvasElement}
 */
const canvas = document.getElementById("canvas");
const gl = canvas.getContext("webgl2");

canvas.width = 800;
canvas.height = 600;

let shaders = [];
let programs = [];
let uniform_locations = [];
let attribute_locations = [];
let buffers = [];
let vertex_arrays = [];

globalThis.shaders = shaders;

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

    get_attribute_location: (program = -1, attribute = "") => attribute_locations.push(gl.getAttribLocation(programs[program], attribute)) - 1,
    get_uniform_location: (program = -1, uniform = "") => uniform_locations.push(gl.getUniformLocation(programs[program], uniform)) - 1,
    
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
    clear: (flags) => gl.clear(flags),
    use_program: (program = -1) => gl.useProgram(programs[program]),
    draw_arrays: (primitive = gl.TRIANGLES, offset = 0, count = 0) => gl.drawArrays(primitive, offset, count),
    delete_shader: (shader) => {gl.deleteShader(shaders[shader]);shaders[shader] = null},
    enable_vertex_attrib_array: (attr) => gl.enableVertexAttribArray(attribute_locations[attr]),

    uniform1f: (loc = -1, x = 0) => gl.uniform1f(uniform_locations[loc], x),
    uniform2f: (loc = -1, x = 0, y = 0) => gl.uniform2f(uniform_locations[loc], x, y),
    uniform3f: (loc = -1, x = 0, y = 0, z = 0) => gl.uniform3f(uniform_locations[loc], x, y, z),
    uniform4f: (loc = -1, x = 0, y = 0, z = 0, w = 0) => gl.uniform4f(uniform_locations[loc], x, y, z, w),

    fetch: (path = "/res/frag.fs") => {
        const xhr = new XMLHttpRequest();
        xhr.open("GET", path, false); // Third parameter: `false` = synchronous
        xhr.send(); // Blocks main thread until request completes
        
        if (xhr.status >= 200 && xhr.status < 300) {
            return xhr.responseText; // Return parsed config
        } else {
            throw new Error(`HTTP error: ${xhr.status}`);
        }
    }

    // mat4: () => gl.uniformMatrix4fv()
}
init().then(() => {
    main();
})