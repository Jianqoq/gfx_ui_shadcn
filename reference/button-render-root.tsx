import { useRef, useState } from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

type Policy = "allow" | "prevent-default" | "prevent-base"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(variables).map(([key, value]) => [`--${key}`, value]))

function Fixture() {
  const [events, setEvents] = useState<string[]>([])
  const [policy, setPolicy] = useState<Policy>("allow")
  const [disabled, setDisabled] = useState(false)
  const [cancelLinkSpace, setCancelLinkSpace] = useState(false)
  const [roomy, setRoomy] = useState(false)
  const authored = useRef<HTMLButtonElement>(null)
  const wrapper = useRef<HTMLElement>(null)
  const log = (name: string) => setEvents(history => [...history, name])
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, color: "var(--foreground)", background: "var(--background)",
    display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 12, padding: 24, minHeight: "100vh",
  }}>
    <form onSubmit={event => {
      event.preventDefault()
      const submitter = (event.nativeEvent as SubmitEvent).submitter as HTMLElement
      const values = [...new FormData(event.currentTarget, submitter)]
      log(`submit:${submitter.dataset.testid}:${JSON.stringify(values)}`)
    }}>
      <Button ref={wrapper} type="button" data-slot="outer-slot" data-testid="outer-native"
        className="button-consumer-class" variant={roomy ? "secondary" : "outline"} size={roomy ? "lg" : "sm"}
        style={{ paddingLeft: 16, paddingRight: 20 }} onClick={() => log("button:native")} render={
          <button ref={authored} type="submit" name="intent" value="archive" data-testid="native"
            data-slot="authored-slot" className="authored-native-class" style={{ paddingLeft: 24 }}
            onClick={event => {
              log("authored:native")
              if (policy === "prevent-default") event.preventDefault()
              if (policy === "prevent-base") event.preventBaseUIHandler()
            }}
          />
        }>Archive</Button>
    </form>
    <Button nativeButton={false} disabled={disabled} focusableWhenDisabled data-testid="outer-link"
      variant="link" onClick={() => log("button:link")} render={
        <a href="#destination" data-testid="link" onClick={() => log("authored:link")} onKeyUp={event => {
          if (cancelLinkSpace && event.key === " ") event.preventBaseUIHandler()
        }} />
      }>Destination</Button>
    <Button nativeButton={false} disabled={disabled} data-testid="custom"
      onClick={() => log("button:custom")} render={(props, state) => (
        <span {...props} data-render-disabled={String(state.disabled)} />
      )}>Custom action</Button>
    <span id="destination">Destination target</span>
    <button hidden data-testid="reset" onClick={() => flushSync(() => setEvents([]))} />
    <button hidden data-testid="cancel-link-space" onClick={() => flushSync(() => setCancelLinkSpace(true))} />
    <button hidden data-testid="toggle-disabled" onClick={() => flushSync(() => setDisabled(value => !value))} />
    <button hidden data-testid="toggle-size" onClick={() => flushSync(() => setRoomy(value => !value))} />
    <button hidden data-testid="check-refs"
      onClick={() => log(`refs:${authored.current === wrapper.current}`)} />
    {(["allow", "prevent-default", "prevent-base"] as const).map(value =>
      <button key={value} hidden data-testid={value} onClick={() => flushSync(() => setPolicy(value))} />)}
    <output hidden data-testid="events">{JSON.stringify(events)}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Fixture />)
