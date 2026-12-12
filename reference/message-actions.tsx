import * as React from "react"
import { createRoot } from "react-dom/client"
import { createPortal, flushSync } from "react-dom"
import { Button } from "./generated/components/button"
import {
  Message, MessageAvatar, MessageContent, MessageFooter, MessageGroup, MessageHeader,
} from "./generated/components/message"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const config = new URLSearchParams(location.search)
installDocumentTheme(config.get("style") ?? "nova", config.get("mode") ?? "light")
const events: string[] = []
Object.assign(window, { messageActions: events })

function Scene() {
  const [align, setAlign] = React.useState<"start" | "end">("start")
  const [footer, setFooter] = React.useState(true)
  const [disabled, setDisabled] = React.useState(false)
  const [quote, setQuote] = React.useState<"start" | "end" | null>(null)
  React.useLayoutEffect(() => {
    Object.assign(window, { messageChange: (name: string) => flushSync(() => {
      if (name === "end") setAlign("end")
      if (name === "quote-start") setQuote("start")
      if (name === "quote-end") setQuote("end")
      if (name === "host-start") setAlign("start")
      if (name === "hide") setFooter(false)
      if (name === "show") {
        setFooter(true)
        setDisabled(true)
      }
    }) })
  }, [])
  return (
    <main style={{ width: 520, height: 360, padding: 24, fontSize: 14, lineHeight: "20px",
      display: "flex", flexDirection: "column", alignItems: "flex-start",
      background: "var(--background)", color: "var(--foreground)" }}>
      <MessageGroup style={{ width: 360 }}>
        <Message data-testid="message" align={align}>
          <MessageAvatar data-testid="avatar">
            <Button data-testid="profile" variant="ghost" size="icon-sm" aria-label="Open profile"
              onClick={() => events.push("profile")}>A</Button>
          </MessageAvatar>
          <MessageContent data-testid="content">
            <MessageHeader data-testid="header">Ada</MessageHeader>
            <div data-testid="body" style={{ height: 40 }}>See the attached note.</div>
            <MessageFooter data-testid="footer" style={{ display: footer ? undefined : "none" }}>
              <Button data-testid="copy" variant="ghost" size="sm" onClick={() => events.push("copy")}>Copy</Button>
              <Button data-testid="retry" variant="ghost" size="sm" disabled={disabled}
                onClick={() => events.push("retry")}>Retry</Button>
            </MessageFooter>
            {quote && createPortal(
              <Message data-testid="quote" align={quote}
                style={{ position: "absolute", top: 208, left: 24, width: 360 }}>
                <MessageAvatar data-testid="quote-avatar">
                  <div style={{ width: 32, height: 32, display: "grid", placeItems: "center" }}>L</div>
                </MessageAvatar>
                <MessageContent data-testid="quote-content">
                  <MessageHeader data-testid="quote-header">Lin</MessageHeader>
                  <div data-testid="quote-body" style={{ height: 40 }}>Original note.</div>
                  <MessageFooter data-testid="quote-footer" data-slot="metadata" style={{ width: "100%" }}>
                    <Button data-testid="reply" variant="outline" size="sm"
                      onClick={() => events.push("reply")}>Reply</Button>
                  </MessageFooter>
                </MessageContent>
              </Message>, document.body)}
          </MessageContent>
        </Message>
      </MessageGroup>
      <Button data-testid="after" variant="outline" onClick={() => events.push("after")}>After</Button>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
