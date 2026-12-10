import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  MessageScroller, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
  MessageScrollerViewport, useMessageScrollerVisibility,
} from "./generated/components/message-scroller"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

installDocumentTheme("nova", "light")

const options = new URLSearchParams(location.search)
const contentClips = options.get("contentClips") === "true"
const wrapperClips = options.get("wrapperClips") === "true"
const gap = Number(options.get("gap"))

function VisibilitySample() {
  const visibility = useMessageScrollerVisibility()
  React.useLayoutEffect(() => { Object.assign(window, { visibility }) }, [visibility])
  return null
}

createRoot(document.getElementById("root")!).render(
  <MessageScrollerProvider defaultScrollPosition="start" scrollPreviousItemPeek={0}>
    <VisibilitySample />
    <MessageScroller style={{ width: 260, height: 180 }}>
      <MessageScrollerViewport data-testid="viewport">
        <MessageScrollerContent data-testid="content" style={{
          height: 120, minHeight: 0, gap: 0, overflow: contentClips ? "hidden" : "visible",
        }}>
          <MessageScrollerItem messageId="shared" data-testid="row" style={{ height: 32 }}>
            Summary
          </MessageScrollerItem>
          <div data-testid="wrapper" style={{
            height: 48, flexShrink: 0, overflow: wrapperClips ? "hidden" : "visible",
          }}>
            <MessageScrollerItem messageId="shared" data-testid="nested"
              style={{ height: 24, marginTop: 48 + gap }}>
              Detail
            </MessageScrollerItem>
          </div>
          <MessageScrollerItem messageId="tail" data-testid="tail"
            style={{ height: 32, marginTop: 40 + gap }}>
            Tail
          </MessageScrollerItem>
        </MessageScrollerContent>
      </MessageScrollerViewport>
    </MessageScroller>
  </MessageScrollerProvider>,
)
