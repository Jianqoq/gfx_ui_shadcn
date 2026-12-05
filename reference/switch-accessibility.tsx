import React, { useState } from "react"
import { createRoot } from "react-dom/client"
import { Label } from "./generated/components/label"
import { Switch } from "./generated/components/switch"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

installDocumentTheme("nova", "light")

function Scene() {
  const [updated, update] = useState(false)
  return <main className="flex flex-col items-start gap-3 p-4">
    <Switch id="direct" data-fixture="direct" aria-label="Notifications" disabled={updated} />
    <div>
      <Label htmlFor="sibling">Auto sync</Label>
      <Switch id="sibling" data-fixture="sibling" aria-label={updated ? undefined : "Sync controls"} nativeButton render={<button />} />
    </div>
    <Switch id="wrapped" data-fixture="wrapped" nativeButton render={props => <Label>
      {updated ? "Saved archive" : "Data archive"}<button {...props}>{props.children}<span>Cloud</span></button>
    </Label>} />
    <Label id="implicit-label">
      Local storage<Switch id="implicit" data-fixture="implicit" aria-label={updated ? "Device backup" : "Hidden input fallback"} />privacy
    </Label>
    <Label aria-label="Notification policy">
      Visible notification label<Switch id="named" data-fixture="named" aria-label="Ignored child name" />
    </Label>
    <div>
      <Label htmlFor="adjacent">Adjacent label</Label>
      <Switch id="adjacent" data-fixture="adjacent" aria-label="Ignored explicit name" />
    </div>
    <Switch id="read-only" data-fixture="read-only" aria-label="Send receipts" readOnly defaultChecked />
    <Switch id="disabled" data-fixture="disabled" aria-label="Delivery tracking" nativeButton render={<button />} disabled defaultChecked />
    <button id="update" onClick={() => update(true)}>Update settings</button>
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
