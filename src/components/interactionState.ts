let transformDragging = false

export function setTransformDragging(active: boolean) {
  transformDragging = active
  if (typeof document !== 'undefined') {
    document.documentElement.dataset.quadroTransformDragging = active ? 'true' : 'false'
  }
}

export function isTransformDragging() {
  return transformDragging
}
