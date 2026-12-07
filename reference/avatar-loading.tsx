import * as React from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import { Avatar, AvatarImage, AvatarFallback } from "./generated/components/avatar"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")

type LifecycleConfig = {
  key?: string
  showImage: boolean
  initials?: string
  showFallbackDetail?: boolean
  delay?: number
  src?: string
  srcSet?: string
  crossOrigin?: "anonymous" | "use-credentials"
  side?: "first" | "second"
}

declare global {
  interface Window {
    updateAvatar: (next: Partial<LifecycleConfig>) => void
    avatarEvents: () => string[]
  }
}

function Lifecycle() {
  const [config, setConfig] = React.useState<LifecycleConfig>({ showImage: false })
  const events = React.useRef<string[]>([])
  const reportStatus = React.useCallback((status: string) => {
    events.current.push(status)
  }, [])
  window.updateAvatar = (next) => flushSync(() => setConfig(current => ({ ...current, ...next })))
  window.avatarEvents = () => [...events.current]
  const image = config.showImage && (
    <AvatarImage
      data-testid="image"
      className={query.has("motion") ? "avatar-image-motion" : undefined}
      src={config.src}
      srcSet={config.srcSet}
      crossOrigin={config.crossOrigin}
      sizes="32px"
      alt="Test portrait"
      onLoadingStatusChange={reportStatus}
    />
  )
  const fallbackContent = (
    <>
      <span data-testid="initials">{config.initials ?? "AL"}</span>
      {config.showFallbackDetail && (
        <strong role="img" aria-label="Status indicator" data-testid="fallback-detail">!</strong>
      )}
    </>
  )
  if (config.side) {
    return ["first", "second"].map(side => (
      <Avatar key={side} data-testid={side}>
        {config.side === side && image}
        <AvatarFallback data-testid={side + "-fallback"}>{fallbackContent}</AvatarFallback>
      </Avatar>
    ))
  }
  return (
    <Avatar data-testid="avatar" key={config.key}>
      {image}
      <AvatarFallback data-testid="fallback" delay={config.delay}>
        {fallbackContent}
      </AvatarFallback>
    </Avatar>
  )
}

createRoot(document.getElementById("root")!).render(<Lifecycle />)
