import React, { useState } from "react"
import { createRoot } from "react-dom/client"
import { Label } from "./generated/components/label"
import { Switch } from "./generated/components/switch"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

installDocumentTheme("nova", "light")

function Scene() {
  const [updated, update] = useState(false)
  const [labelVisible, setLabelVisible] = useState(true)
  const [referenceIndex, setReferenceIndex] = useState(0)
  const references = [
    { phase: "automatic", ids: undefined },
    { phase: "explicit", ids: "second-ordered-label first-ordered-label" },
    { phase: "missing", ids: "missing-ordered-label" },
    { phase: "empty", ids: "" },
  ]
  const reference = references[referenceIndex]
  return <main className="flex flex-col items-start gap-3 p-4">
    <Switch id="direct" data-fixture="direct" aria-label="Notifications" disabled={updated} />
    <div>
      <Label htmlFor="sibling">Auto sync</Label>
      <Switch id="sibling" data-fixture="sibling" aria-label={updated ? undefined : "Sync controls"} required={updated} nativeButton render={<button />} />
      <Label htmlFor="sibling" style={{ display: labelVisible ? undefined : "none" }}>Backup sync</Label>
    </div>
    <Switch id="wrapped" data-fixture="wrapped" nativeButton render={props => <Label>
      {updated ? "Saved archive" : "Data archive"}<button {...props}>{props.children}<span>Cloud</span></button>
    </Label>} />
    <Label id="extra-implicit-label" htmlFor="implicit">Earlier external label</Label>
    <Label id="implicit-label">
      Local storage<Switch id="implicit" data-fixture="implicit" aria-label={updated ? "Device backup" : "Hidden input fallback"} />privacy
    </Label>
    <Label aria-label="Notification policy">
      Visible notification label<Switch id="named" data-fixture="named" aria-label="Ignored child name" />
    </Label>
    <div>
      <Label id="earlier-adjacent-label" htmlFor="adjacent">Earlier alternative</Label>
      <Switch id="adjacent" data-fixture="adjacent" aria-label="Ignored explicit name" />
      <Label id="adjacent-label" htmlFor="adjacent" style={{ display: labelVisible ? undefined : "none" }}>
        Adjacent label<span style={{ display: "none" }}>Extra detail</span>
      </Label>
    </div>
    <div>
      <Label id="first-ordered-label" htmlFor="ordered">First ordered label</Label>
      <Label id="second-ordered-label" htmlFor="ordered">Second ordered label</Label>
      <Switch id="ordered" data-fixture="ordered" aria-label="Ignored ordered name" aria-labelledby={reference.ids} />
    </div>
    <Switch id="read-only" data-fixture="read-only" aria-label="Send receipts" readOnly required defaultChecked />
    <Switch id="disabled" data-fixture="disabled" aria-label="Delivery tracking" nativeButton render={<button />} disabled defaultChecked />
    <button id="update" onClick={() => update(true)}>Update settings</button>
    <button id="toggle-label-display" onClick={() => setLabelVisible(!labelVisible)}>Toggle label display</button>
    <button id="cycle-label-reference" aria-label={reference.phase} onClick={() => setReferenceIndex((referenceIndex + 1) % references.length)}>Change label reference</button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
