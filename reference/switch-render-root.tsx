import { createElement, useLayoutEffect, useRef, useState } from "react"
import { mergeProps } from "@base-ui/react/merge-props"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Switch } from "./generated/components/switch"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Options = { disabled: boolean, fieldset: boolean, readOnly: boolean, cancel: boolean }
declare global {
  interface Window {
    configureSwitchRoots: (patch: Partial<Options>) => void
    switchRootEvents: string[]
  }
}

const parameters = new URLSearchParams(location.search)
installDocumentTheme(parameters.get("style") ?? "nova", parameters.get("mode") ?? "light")
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Scene() {
  const [options, setOptions] = useState<Options>({ disabled: false, fieldset: false, readOnly: false, cancel: false })
  const events = useRef<string[]>([])
  useLayoutEffect(() => {
    window.configureSwitchRoots = patch => flushSync(() => setOptions(current => ({ ...current, ...patch })))
    window.switchRootEvents = events.current
  }, [])
  const part = (name: string, left: number, nativeButton: boolean) => {
    const tag = nativeButton ? "button" : "div"
    const author = (event: React.MouseEvent & { preventBaseUIHandler?: () => void }) => {
      events.current.push(name + ":click")
      if (options.cancel) event.preventBaseUIHandler?.()
    }
    return <Switch
      data-testid={name}
      aria-label={name}
      name={name}
      value="yes"
      uncheckedValue="no"
      size={nativeButton ? "default" : "sm"}
      nativeButton={nativeButton}
      disabled={options.disabled}
      readOnly={options.readOnly}
      required
      style={at(left, 44)}
      onCheckedChange={checked => events.current.push(name + ":" + checked)}
      render={props => createElement(tag, mergeProps(props, { "data-authored": name, onClick: author }),
        props.children,
        <span data-testid={name + "-target"} style={{ position: "absolute", inset: "3px 6px", zIndex: 1 }} />,
      )}
    />
  }
  return <form data-testid="form" style={{ position: "relative", minHeight: "100vh", background: "var(--background)" }}>
    <input data-testid="before" aria-label="Before" style={{ ...at(20, 19), width: 1, height: 1, opacity: 0 }} />
    <fieldset data-testid="fieldset" disabled={options.fieldset} style={{ position: "absolute", inset: 0, pointerEvents: "none" }}>
      <div style={{ pointerEvents: "auto" }}>
        {part("native", 62, true)}
        {part("custom", 139, false)}
      </div>
    </fieldset>
  </form>
}

createRoot(document.getElementById("root")!).render(<Scene />)
