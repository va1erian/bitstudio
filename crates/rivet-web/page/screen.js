"use strict";
// The canvas: one picture, drawn by the shader the PC player uses too.
class GameScreen {
  constructor(canvas, player, look) {
    this.canvas = canvas;
    this.player = player;
    this.look = look;
    this.gl = canvas.getContext("webgl2", { alpha: false, antialias: false });
    if (!this.gl) throw new Error("This browser does not have WebGL 2.");
    // What the graphics card held is gone after a loss, so all is made again.
    canvas.addEventListener("webglcontextlost", (event) => event.preventDefault());
    canvas.addEventListener("webglcontextrestored", () => {
      this.prepare();
      this.draw();
    });
    this.prepare();
    this.follow();
  }

  prepare() {
    const { gl, player } = this;
    const program = gl.createProgram();
    for (const [stage, text] of [
      [gl.VERTEX_SHADER, wasm_bindgen.vertex_shader()],
      [gl.FRAGMENT_SHADER, wasm_bindgen.fragment_shader()],
    ]) {
      const shader = gl.createShader(stage);
      gl.shaderSource(shader, text);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) {
      const shaders = gl.getAttachedShaders(program);
      const reasons = shaders.map((shader) => gl.getShaderInfoLog(shader));
      throw new Error(`The shader does not work here.\n${reasons.join("\n")}`);
    }
    gl.useProgram(program);
    // The one block and the one texture are at the units 0 they start with.
    gl.bindBufferBase(gl.UNIFORM_BUFFER, 0, gl.createBuffer());
    gl.bindVertexArray(gl.createVertexArray());
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, player.width(), player.height());
  }

  // Keeps the canvas as large as it is shown, in the display's own pixels:
  // only then are whole factors whole.
  follow() {
    const resize = (width, height) => {
      this.canvas.width = Math.max(1, width);
      this.canvas.height = Math.max(1, height);
      // This cleared it, and the picture is not drawn again before the next step.
      this.draw();
    };
    const watcher = new ResizeObserver(([entry]) => {
      const exact = entry.devicePixelContentBoxSize?.[0];
      const { width, height } = entry.contentRect;
      if (exact) resize(exact.inlineSize, exact.blockSize);
      else resize(Math.round(width * devicePixelRatio), Math.round(height * devicePixelRatio));
    });
    try {
      watcher.observe(this.canvas, { box: "device-pixel-content-box" });
    } catch {
      watcher.observe(this.canvas);
    }
  }

  draw() {
    const { gl, player, canvas, look } = this;
    const { width, height } = canvas;
    gl.viewport(0, 0, width, height);
    const uniforms = player.uniforms(width, height, look.crt, look.whole);
    gl.bufferData(gl.UNIFORM_BUFFER, uniforms, gl.DYNAMIC_DRAW);
    gl.texSubImage2D(
      gl.TEXTURE_2D, 0, 0, 0, player.width(), player.height(),
      gl.RGBA, gl.UNSIGNED_BYTE, player.picture(),
    );
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
}
