import React, { createElement, useLayoutEffect, useRef, useState } from "react"
import { mergeProps } from "@base-ui/react/merge-props"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Checkbox } from "./generated/components/checkbox"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const at = (left: number, top: number) => ({ position: "absolute", left, top } as const)
const defaults = {
  disabled: false, fieldset: false, readOnly: false, mixed: false,
  cancelClick: false, cancelEnter: false, cancelChange: false,
  disabledSubmitter: false, hideSubmitter: false,
}
type Options = typeof defaults
declare global {
  interface Window {
    checkboxOptions: (patch: Partial<Options>) => void
    checkboxEvents: string[]
  }
}

function Scene() {
  const [options, setOptions] = useState(defaults)
  const events = useRef<string[]>([])
  useLayoutEffect(() => {
    window.checkboxOptions = patch => flushSync(() => setOptions(current => ({ ...current, ...patch })))
    window.checkboxEvents = events.current
  }, [])
  const root = (id: string, tag: "button" | "div" | "a" | null, left: number) => {
    return <Checkbox
      aria-label={id} data-testid={id} name={id === "default" ? undefined : id} value="yes" uncheckedValue="no"
      nativeButton={tag === "button"} disabled={options.disabled}
      readOnly={options.readOnly} indeterminate={options.mixed} style={at(left, 34)}
      onCheckedChange={(checked, details) => {
        events.current.push(id + ":" + checked)
        if (options.cancelChange) details.cancel()
      }}
      render={tag ? props => createElement(tag, mergeProps(props, {
        "data-author": id,
        ...(tag === "a" ? { href: "#destination" } : {}),
        onClick: (event: React.MouseEvent & { preventBaseUIHandler?: () => void }) => {
          events.current.push(id + ":click")
          if (options.cancelClick) event.preventBaseUIHandler?.()
        },
        onKeyDown: (event: React.KeyboardEvent) => {
          if (options.cancelEnter && event.key === "Enter") {
            events.current.push(id + ":cancel-enter")
            event.preventDefault()
          }
        },
      }), props.children,
      <span style={{ position: "absolute", inset: 4, zIndex: 1 }} data-testid={id + "-child"}
        onClick={() => events.current.push(id + ":child")} />) : undefined}
    />
  }
  return <form data-testid="form" style={{ ...at(0, 0), width: "100vw", height: "100vh", background: "var(--background)" }}
    onSubmit={event => {
      event.preventDefault()
      const submit = (event.nativeEvent as SubmitEvent).submitter as HTMLElement
      events.current.push("submit:" + submit.dataset.testid)
    }}>
    <div data-testid="before" tabIndex={0} style={{ ...at(12, 16), width: 2, height: 2 }} />
    <fieldset disabled={options.fieldset} style={{ ...at(0, 0), inset: 0, pointerEvents: "none" }}>
      <div style={{ pointerEvents: "auto" }}>
        {root("native", "button", 40)}
        {root("custom", "div", 92)}
        {root("anchor", "a", 144)}
        {root("default", null, 196)}
      </div>
    </fieldset>
    {!options.hideSubmitter && <button style={at(120, 72)} name="action" value="save" type="submit"
      data-testid="submitter" disabled={options.disabledSubmitter}
      onClick={() => events.current.push("submitter:click")}>Save</button>}
  </form>
}
createRoot(document.getElementById("root")!).render(<Scene />)
