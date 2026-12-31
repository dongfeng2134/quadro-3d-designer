const EYE = [2, 1.5, 2]
const TARGET = [0, 0, 0]
const UP = [0, 1, 0]
const TAN_HALF_FOV = Math.tan((50 * Math.PI) / 360)

function subtract(a, b) {
  return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

function dot(a, b) {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

function cross(a, b) {
  return [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ]
}

function normalize(vector) {
  const length = Math.hypot(...vector)
  return vector.map(value => value / length)
}

const Z_AXIS = normalize(subtract(EYE, TARGET))
const X_AXIS = normalize(cross(UP, Z_AXIS))
const Y_AXIS = cross(Z_AXIS, X_AXIS)

export function cameraFor(viewport) {
  return {
    aspect: viewport.width / viewport.height,
  }
}

export function project(viewport, camera, point) {
  const relative = [
    point[0] * 0.001 - EYE[0],
    point[1] * 0.001 - EYE[1],
    point[2] * 0.001 - EYE[2],
  ]
  const distance = -dot(relative, Z_AXIS)
  const ndcX = dot(relative, X_AXIS) / (camera.aspect * TAN_HALF_FOV * distance)
  const ndcY = dot(relative, Y_AXIS) / (TAN_HALF_FOV * distance)
  return {
    x: viewport.left + (ndcX + 1) * viewport.width / 2,
    y: viewport.top + (1 - ndcY) * viewport.height / 2,
  }
}
