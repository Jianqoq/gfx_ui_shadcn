import { createElement, useLayoutEffect, useRef, useState } from "react"
import { mergeProps } from "@base-ui/react/merge-props"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Switch } from "./generated/components/switch"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

type Cancellation = "none" | "default" | "component" | "both" | "proposal"
type Options = { readOnly: boolean, disabled: boolean, fieldset: boolean, cancellation: Cancellation }
declare global {
  interface Window {
    configureSwitchDefaults: (patch: Partial<Options>) => void
    switchDefaultEvents: Array<string | [string, string][]>
  }
}

const parameters = new URLSearchParams(location.search)
installDocumentTheme(parameters.get("style") ?? "nova", parameters.get("mode") ?? "light")
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)

function Scene() {
  const [options, setOptions] = useState<Options>({
    readOnly: false, disabled: false, fieldset: false, cancellation: "none",
  })
  const events = useRef<Window["switchDefaultEvents"]>([])
  useLayoutEffect(() => {
    window.configureSwitchDefaults = patch => flushSync(() => setOptions(current => ({ ...current, ...patch })))
    window.switchDefaultEvents = events.current
  }, [])
  const renderSwitch = (id: "anchor" | "submit" | "reset" | "custom", left: number) => {
    const native = id === "submit" || id === "reset"
    const tag = native ? "button" : id === "anchor" ? "a" : "div"
    const onClick = (event: React.MouseEvent & { preventBaseUIHandler(): void }) => {
      events.current.push(id + ":click")
      if (options.cancellation === "component" || options.cancellation === "both") event.preventBaseUIHandler()
      if (options.cancellation === "default" || options.cancellation === "both") event.preventDefault()
    }
    return <Switch
      data-testid={id}
      aria-label={id}
      name={id}
      value="yes"
      uncheckedValue="no"
      nativeButton={native}
      readOnly={options.readOnly}
      disabled={options.disabled}
      style={at(left, 43)}
      onCheckedChange={(checked, details) => {
        events.current.push(id + ":" + checked)
        if (options.cancellation === "proposal") details.cancel()
      }}
      render={props => createElement(tag, mergeProps(props, {
        onClick,
        ...(native ? { type: id, name: "action", value: id } : {}),
        ...(id === "anchor" ? { href: "#destination" } : {}),
      }))}
    />
  }
  return <form
    data-testid="form"
    style={{ position: "relative", minHeight: "100vh", background: "var(--background)" }}
    onSubmit={event => {
      event.preventDefault()
      events.current.push([...new FormData(event.currentTarget, (event.nativeEvent as SubmitEvent).submitter).entries()] as [string, string][])
    }}
    onReset={() => events.current.push("form:reset")}
  >
    <input data-testid="editor" name="editor" defaultValue="seed" aria-label="Editor"
      style={{ ...at(8, 3), width: 12, height: 10, opacity: 0 }} />
    <fieldset disabled={options.fieldset} style={{ position: "absolute", inset: 0 }}>
      {renderSwitch("anchor", 20)}
      {renderSwitch("submit", 70)}
      {renderSwitch("reset", 120)}
      {renderSwitch("custom", 170)}
    </fieldset>
    <div id="destination" style={at(0, 0)} />
  </form>
}
createRoot(document.getElementById("root")!).render(<Scene />)
