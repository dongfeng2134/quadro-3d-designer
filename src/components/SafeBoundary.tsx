import { Component } from 'react'
import type { ReactNode } from 'react'

/** Renders nothing if its children throw (e.g. a failed asset/HDR fetch). */
export default class SafeBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  constructor(props: { children: ReactNode }) {
    super(props)
    this.state = { failed: false }
  }
  static getDerivedStateFromError() {
    return { failed: true }
  }
  componentDidCatch() { /* swallow — optional decoration only */ }
  render() {
    if (this.state.failed) return null
    return this.props.children
  }
}
