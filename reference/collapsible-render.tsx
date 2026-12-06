import { createElement } from "react"
import { createRoot } from "react-dom/client"
import { mergeProps } from "@base-ui/react/merge-props"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./generated/components/collapsible"
import "./generated/reference.css"

const scenario = new URLSearchParams(location.search).get("case") ?? "button"
const tag = scenario.startsWith("link") ? "a" : scenario.endsWith("div") ? "div" : "button"
const href = tag === "a" ? "#destination" : undefined
const disabled = scenario.startsWith("disabled")
const fieldset = scenario.startsWith("fieldset")
const events: string[] = []
Object.assign(window, { disclosureRenderEvents: events })

createRoot(document.getElementById("root")!).render(
  <form style={{ padding: 20 }} onSubmit={event => {
    event.preventDefault()
    events.push("submit:" + new FormData(event.currentTarget, event.nativeEvent.submitter).get("source"))
  }}>
    <fieldset disabled={fieldset} style={{ border: 0, padding: 0, margin: 0 }}>
      <Collapsible onOpenChange={(open, details) => {
        events.push(open ? "open" : "close")
        if (scenario === "veto") details.cancel()
      }}>
        <CollapsibleTrigger
          nativeButton={tag === "button"}
          disabled={disabled}
          data-testid="trigger"
          aria-label="Authored disclosure"
          render={props => createElement(tag, mergeProps(props, {
            "data-slot": "authored-trigger",
            href,
            ...(scenario === "submit" ? { type: "submit", name: "source", value: "trigger" } : {}),
            style: { display: "flex", alignItems: "center", width: 224, height: 38, paddingLeft: 12,
              background: "#dce6f4", color: "#142036", border: 0, textAlign: "left" },
            onClick: (event: React.MouseEvent & { preventBaseUIHandler?: () => void }) => {
              events.push("author")
              if (scenario === "link-component-cancel") event.preventBaseUIHandler?.()
              if (scenario === "link-default-cancel") event.preventDefault()
            },
          }), <span data-testid="caption">Custom disclosure</span>)}
        />
        <CollapsibleContent data-testid="panel">Expanded details</CollapsibleContent>
      </Collapsible>
    </fieldset>
    <div id="destination" />
  </form>,
)
