import * as React from "react";
import { Dialog, DialogTrigger, DialogContent, DialogClose, DialogHeader, DialogFooter,
  DialogTitle, DialogDescription } from "./generated/components/dialog";
import { Button } from "./generated/components/button";
import { Input } from "./generated/components/input";

export function Dialogs({ theme, style }) {
  const params = new URLSearchParams(location.search), mode = params.get("mode") || "light";
  const kind = params.get("kind") || "modal";
  const scroll = params.get("scroll") === "1";
  const [open, setOpen] = React.useState(false), [nested, setNested] = React.useState(false);
  const [outside, setOutside] = React.useState(0);
  const [pointerDisabled, setPointerDisabled] = React.useState(true);
  const [modalOverride, setModalOverride] = React.useState<undefined | boolean | "trap-focus">();
  const [focusCalls, setFocusCalls] = React.useState(0);
  const [events, setEvents] = React.useState<any[]>([]), [complete, setComplete] = React.useState<boolean[]>([]);
  const actions = React.useRef(null), outsideRef = React.useRef(null), saveRef = React.useRef(null);
  React.useLayoutEffect(() => {
    Object.entries(theme(mode)).forEach(([key, value]) => document.body.style.setProperty(key, value as string));
    document.body.className = `style-${style} ${mode === "dark" ? "dark" : ""}`;
    return () => { document.body.className = ""; };
  }, [mode, style]);
  return <main style={{ minHeight: scroll ? 1600 : "100vh", padding: 32, background: "var(--background)", color: "var(--foreground)" }}>
    <h1 style={{ fontSize: 24, lineHeight: "32px", fontWeight: 600, marginBottom: 24 }}>Native component acceptance</h1>
    <div style={{ display: "flex", gap: 12 }}>
      <Button ref={outsideRef} variant="outline" data-testid="outside" onClick={() => setOutside(n => n + 1)}>Outside action</Button>
      <Dialog open={open} modal={modalOverride ?? (kind.startsWith("nonmodal") ? false : kind.startsWith("trap") ? "trap-focus" : true)}
        actionsRef={actions} disablePointerDismissal={kind.endsWith("no-outside") || kind === "nonmodal-focus-out-disabled" || (kind === "nonmodal-live" && pointerDisabled)}
        onOpenChange={(next, details) => {
          setEvents(old => [...old, { open: next, reason: details.reason, trigger: details.trigger?.getAttribute("data-testid") ?? null }]);
          if (kind === "held" && !next) details.preventUnmountOnClose();
          if ((kind === "veto" || kind === "nonmodal-veto-focus-out") && !next) details.cancel();
          else if (kind === "controlled") {}
          else if (kind === "reentrant") setOpen(false);
          else setOpen(next);
        }} onOpenChangeComplete={next => setComplete(old => [...old, next])}>
        <DialogTrigger data-testid="trigger" render={<Button variant="outline" />}>Edit profile</DialogTrigger>
        <DialogContent data-testid="content" showCloseButton={kind !== "no-close"}
          initialFocus={kind === "no-initial" ? false : kind === "initial-target" ? saveRef : undefined}
          finalFocus={kind === "no-final" ? false : kind === "final-target" ? outsideRef : kind === "held" ? () => { setFocusCalls(n => n + 1); return true; } : undefined}>
          <DialogHeader data-testid="header"><DialogTitle data-testid="title">Edit profile</DialogTitle>
            <DialogDescription data-testid="description">Make changes to your profile. Save when you are finished.</DialogDescription></DialogHeader>
          <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
            <label htmlFor="name">Name</label><Input id="name" aria-label="Name" defaultValue="Ada Lovelace" data-testid="name" />
            <Dialog open={nested} onOpenChange={setNested}>
              <DialogTrigger data-testid="nested-trigger" render={<Button variant="outline" />}>Open nested dialog</DialogTrigger>
              <DialogContent data-testid="nested-content" showCloseButton={false}>
                <DialogHeader><DialogTitle>Nested dialog</DialogTitle><DialogDescription>Only the top dialog is active.</DialogDescription></DialogHeader>
                <DialogFooter><DialogClose data-testid="nested-close" render={<Button />}>Close nested</DialogClose></DialogFooter>
              </DialogContent>
            </Dialog>
          </div>
          {scroll && <div data-testid="scroll-viewport" style={{ height: 100, flexShrink: 0, overflow: "auto" }}>
            <div style={{ height: 360, padding: 8, background: "var(--muted)" }}>Scrollable dialog content</div>
          </div>}
          <DialogFooter data-testid="footer" showCloseButton={kind === "footer-close"}>
            <DialogClose data-testid="cancel" render={<Button variant="outline" />}>Cancel</DialogClose>
            <Button ref={saveRef} data-testid="save">Save changes</Button>
          </DialogFooter>
          {/* Setter controls belong to the popup: clicking even a hidden outside button is still
              an outside press in non-modal mode, rather than a pure application prop change. */}
    {scroll && <>
      <button hidden data-testid="mode-nonmodal" onClick={() => setModalOverride(false)}>Non-modal</button>
      <button hidden data-testid="mode-trap" onClick={() => setModalOverride("trap-focus")}>Trap focus</button>
      <button hidden data-testid="mode-modal" onClick={() => setModalOverride(true)}>Modal</button>
    </>}
        </DialogContent>
        <button data-testid="imperative-close" onClick={() => (kind === "held" || kind === "force-open") ? actions.current?.unmount() : actions.current?.close()}>Imperative close</button>
      </Dialog>
    </div>
    <div style={{ marginTop: 24, width: 760, height: 240, padding: 24, background: "var(--muted)",
      borderRadius: 14, border: "1px solid var(--border)", fontSize: 16, lineHeight: "24px" }}>
      Background text and structure remain visible behind the modal overlay.<br />
      Dialogs must isolate focus and pointer input without reparenting their native owners.
    </div>
    <button hidden data-testid="enable-dismissal" onClick={() => setPointerDisabled(false)}>Enable outside dismissal</button>
    <output hidden data-testid="state">{JSON.stringify({ open, nested, outside, events, complete, focusCalls })}</output>
  </main>;
}
