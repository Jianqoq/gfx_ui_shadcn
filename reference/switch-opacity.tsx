import { createElement, useLayoutEffect, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Label } from "./generated/components/label"
import { Switch } from "./generated/components/switch"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

declare global {
  interface Window {
    disablePaintedSwitch: (disabled: boolean) => void
    disableLabelledSwitches: () => void
  }
}
const parameters = new URLSearchParams(location.search)
installDocumentTheme(parameters.get("style") ?? "nova", parameters.get("mode") ?? "light")
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Scene() {
  const [disabled, setDisabled] = useState(false)
  const [labelsDisabled, setLabelsDisabled] = useState(false)
  useLayoutEffect(() => {
    window.disablePaintedSwitch = disabled => flushSync(() => setDisabled(disabled))
    window.disableLabelledSwitches = () => flushSync(() => setLabelsDisabled(true))
  }, [])
  return <main style={{ position: "relative", minHeight: "100vh", background: "var(--background)" }}>
    <Switch size="sm" aria-label="Painted Switch" data-testid="switch" disabled={disabled}
      style={at(48, 42)}
      render={props => createElement("div", props, props.children,
        <span data-testid="red" style={{ ...at(17, -9), width: 26, height: 8,
          background: "#ff0000", pointerEvents: "none", zIndex: 1 }} />,
        <span data-testid="blue" style={{ ...at(25, -5), width: 26, height: 8,
          background: "#0000ff", pointerEvents: "none", zIndex: 2 }} />,
      )} />
    <span data-testid="sibling" style={{ ...at(120, 37), width: 12, height: 12, background: "#00ff00" }} />
    <Label data-testid="sibling-label" htmlFor="sibling-switch" style={at(15, 70)}>Sibling label</Label>
    <Switch id="sibling-switch" data-testid="sibling-switch" nativeButton disabled={labelsDisabled}
      style={at(100, 67)} render={<button />} />
    <Switch id="wrapped-switch" data-testid="wrapped-switch" nativeButton disabled={labelsDisabled}
      style={at(85, -3)}
      render={props => <Label data-testid="wrapped-label" style={{ ...at(15, 97), width: 130, height: 20 }}>
        <span>Wrapped label</span>
        <button {...props} />
      </Label>} />
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
