// Vertex shader for the Open3DS Maker 3D proof-of-concept.
// Compile with picasso to vshader.shbin (see README.md).
attribute vec4 aPosition;
uniform mat4 projection;
uniform mat4 modelView;

void main() {
    gl_Position = projection * modelView * aPosition;
}
