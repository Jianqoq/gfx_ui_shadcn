import * as React from "react"
import { flushSync } from "react-dom"
import { createRoot } from "react-dom/client"
import {
  Avatar,
  AvatarBadge,
  AvatarFallback,
  AvatarGroup,
  AvatarGroupCount,
  AvatarImage,
} from "./generated/components/avatar"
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
    updateAvatarScope: (outer: AvatarSize, inner: AvatarSize) => void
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

type AvatarSize = "default" | "sm" | "lg"

function ScopeIcon({ id, wrapped }: { id: string; wrapped: boolean }) {
  const icon = (
    <svg data-testid={id} width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2">
      <path d="M4 8h8M8 4v8" />
    </svg>
  )
  return wrapped ? <span>{icon}</span> : icon
}

function BadgeScope() {
  const [{ outer, inner }, setSizes] = React.useState<{ outer: AvatarSize; inner: AvatarSize }>({
    outer: "default",
    inner: "default",
  })
  window.updateAvatarScope = (outer, inner) => flushSync(() => setSizes({ outer, inner }))
  return (
    <main style={{ display: "flex", alignItems: "start", gap: 32, padding: 24 }}>
      {[false, true].map(wrapped => {
        const kind = wrapped ? "wrapped" : "direct"
        return (
          <section key={kind} style={{ display: "flex", flexDirection: "column", gap: 16 }}>
            <div style={{ position: "relative", width: 48, height: 48 }}>
              <AvatarBadge data-testid={kind + "-detached"}>
                <ScopeIcon id={kind + "-detached-icon"} wrapped={wrapped} />
              </AvatarBadge>
            </div>
            <Avatar size={outer}>
              <Avatar size={inner}>
                <AvatarBadge data-testid={kind + "-nested"}>
                  <ScopeIcon id={kind + "-nested-icon"} wrapped={wrapped} />
                </AvatarBadge>
              </Avatar>
            </Avatar>
            <AvatarGroup>
              <Avatar size={outer} />
              <Avatar size={inner} />
              <AvatarGroupCount data-testid={kind + "-count"}>
                <ScopeIcon id={kind + "-count-icon"} wrapped={wrapped} />
              </AvatarGroupCount>
            </AvatarGroup>
          </section>
        )
      })}
    </main>
  )
}

createRoot(document.getElementById("root")!).render(query.has("scope") ? <BadgeScope /> : <Lifecycle />)
