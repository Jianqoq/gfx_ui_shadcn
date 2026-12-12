import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  MessageScroller, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
  MessageScrollerViewport, useMessageScroller, useMessageScrollerVisibility,
} from "./generated/components/message-scroller"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

installDocumentTheme("nova", "light")

function Probe() {
  const commands = useMessageScroller()
  const visibility = useMessageScrollerVisibility()
  React.useLayoutEffect(() => {
    Object.assign(window, { commands, visibility })
  }, [commands, visibility])
  return null
}

function Scene() {
  const [old, setOld] = React.useState(true)
  const [extra, setExtra] = React.useState(!new URLSearchParams(location.search).has("live"))
  const [watching, setWatching] = React.useState(true)
  React.useLayoutEffect(() => {
    Object.assign(window, { setOld, setExtra, setWatching })
  }, [])
  return (
    <MessageScrollerProvider defaultScrollPosition="start" scrollPreviousItemPeek={0}>
      {watching && <Probe />}
      <MessageScroller style={{ width: 260, height: 100 }}>
        <MessageScrollerViewport data-testid="viewport">
          <MessageScrollerContent style={{ padding: 0, gap: 0 }}>
            {old && <MessageScrollerItem data-testid="old" messageId="shared" style={{ height: 56 }}>Old</MessageScrollerItem>}
            <MessageScrollerItem data-testid="middle" messageId="middle" style={{ height: 216 }}>Middle</MessageScrollerItem>
            {extra && <MessageScrollerItem data-testid="new" messageId="shared" style={{ height: 56 }}>New</MessageScrollerItem>}
          </MessageScrollerContent>
        </MessageScrollerViewport>
      </MessageScroller>
    </MessageScrollerProvider>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
