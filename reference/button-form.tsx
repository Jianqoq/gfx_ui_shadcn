import { useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Input } from "./generated/components/input"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(variables).map(([key, value]) => [`--${key}`, value]))

function Fixture() {
  const [blocker, setBlocker] = useState(true)
  const [cancel, setCancel] = useState(true)
  const [hidden, setHidden] = useState(false)
  const [history, setHistory] = useState<unknown[]>([])
  const [cancels, setCancels] = useState(0)
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, background: "var(--background)", color: "var(--foreground)",
    display: "flex", flexDirection: "column", gap: 8, padding: 24, minHeight: "100vh",
  }}>
    <form id="owner" style={{ display: "flex", flexDirection: "column", gap: 8 }} onClick={event => {
      if ((event.target as HTMLElement).closest("[data-testid=cancel]")) {
        event.preventDefault()
        setCancels(count => count + 1)
      }
    }} onSubmit={event => {
      event.preventDefault()
      const submitter = (event.nativeEvent as SubmitEvent).submitter as HTMLButtonElement | null
      const data = Array.from(new FormData(event.currentTarget, submitter))
      setHistory(history => [...history, { submitter: submitter?.dataset.testid, data }])
    }}>
      <Input data-testid="before" aria-label="Before" name="before" defaultValue="alpha" required />
      <Button data-testid="ordinary">Ordinary</Button>
      {blocker && <Button data-testid="blocked" type="submit" disabled>Blocked</Button>}
      {cancel && <Button data-testid="cancel" type="submit">Cancel</Button>}
      <Button data-testid="submit" type="submit" name="action" value="open" hidden={hidden}>Open</Button>
      <Input data-testid="after" aria-label="After" name="after" defaultValue="omega" />
      <Button data-testid="reset" type="reset">Reset</Button>
    </form>
    <Button data-testid="external" form="owner" type="submit" name="action" value="outside" formNoValidate>External</Button>
    <Button data-testid="custom" form="owner" type="submit" nativeButton={false} render={<span />}>Custom</Button>
    <button hidden data-testid="remove-blocker" onClick={() => flushSync(() => setBlocker(false))} />
    <button hidden data-testid="remove-cancel" onClick={() => flushSync(() => setCancel(false))} />
    <button hidden data-testid="hide-submit" onClick={() => flushSync(() => setHidden(true))} />
    <output hidden data-testid="state">{JSON.stringify({ history, cancels })}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Fixture />)
