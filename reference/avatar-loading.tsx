import * as React from "react"
import { createPortal, flushSync } from "react-dom"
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
  alt?: string
}

declare global {
  interface Window {
    updateAvatar: (next: Partial<LifecycleConfig>) => void
    avatarEvents: () => string[]
    updateAvatarScope: (outer: AvatarSize, inner: AvatarSize) => void
    moveAvatarPortal: (attached: boolean) => void
    updateAvatarPortalImage: (src: string) => void
  }
}

function Lifecycle() {
  const [config, setConfig] = React.useState<LifecycleConfig>({ showImage: false })
  const [activations, setActivations] = React.useState(0)
  const custom = query.has("render")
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
      alt={config.alt ?? "Test portrait"}
      render={custom ? <img data-authored-part="image" draggable={false} /> : undefined}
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
  const avatar = (
    <Avatar
      data-testid="avatar"
      key={config.key}
      size={custom ? "lg" : "default"}
      render={custom ? (
        <button
          type="button"
          aria-label="Open profile"
          data-activations={activations}
          style={{ padding: 0, border: 0 }}
          onClick={() => setActivations(value => value + 1)}
        />
      ) : undefined}
    >
      {image}
      <AvatarFallback
        data-testid="fallback"
        delay={config.delay}
        render={custom ? <span data-authored-part="fallback" aria-label="Profile initials" /> : undefined}
      >
        {fallbackContent}
      </AvatarFallback>
    </Avatar>
  )
  return custom ? (
    <AvatarGroup data-testid="render-group">
      {avatar}
      <Avatar data-testid="render-sibling" />
      <AvatarGroupCount data-testid="render-count">+2</AvatarGroupCount>
    </AvatarGroup>
  ) : avatar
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

function PortalScope() {
  const [target] = React.useState(() => document.createElement("div"))
  const [src, setSrc] = React.useState("")
  const avatar = React.useRef<HTMLSpanElement>(null)
  const outside = React.useRef<HTMLDivElement>(null)
  React.useLayoutEffect(() => {
    outside.current!.append(target)
    window.moveAvatarPortal = attached => (attached ? avatar.current! : outside.current!).append(target)
    window.updateAvatarPortalImage = src => flushSync(() => setSrc(src))
    return () => target.remove()
  }, [target])
  return (
    <main style={{ display: "flex", alignItems: "start", gap: 32, padding: 24 }}>
      <Avatar ref={avatar} size="sm">
        {src && <AvatarImage data-testid="portal-image" src={src} alt="Profile picture" />}
        {createPortal(
          <>
            <AvatarBadge data-testid="portal-badge">
              <ScopeIcon id="portal-icon" wrapped={false} />
            </AvatarBadge>
            <AvatarFallback data-testid="portal-fallback">AL</AvatarFallback>
          </>,
          target,
        )}
      </Avatar>
      <div ref={outside} style={{ position: "relative", width: 48, height: 48 }} />
    </main>
  )
}

const scene = query.has("portal") ? <PortalScope /> : query.has("scope") ? <BadgeScope /> : <Lifecycle />
createRoot(document.getElementById("root")!).render(scene)
