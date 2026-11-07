import { useState, type CSSProperties } from "react";
import { Alert, AlertAction, AlertDescription, AlertTitle } from "./generated/components/alert";
import { Button } from "./generated/components/button";

export function AlertLayout({style, theme}: {
  style: string;
  theme: (mode: string) => CSSProperties;
}) {
  const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light";
  const [rtl, setRtl] = useState(false);
  const [hidden, setHidden] = useState(false);
  const [marked, setMarked] = useState(true);
  const [custom, setCustom] = useState(false);
  const [clicked, setClicked] = useState(false);

  return <main
    className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
    style={{...theme(mode), width: 520, height: 240, padding: 24, background: "var(--background)",
      color: "var(--foreground)", display: "flex", flexDirection: "column", gap: 16}}
  >
    <section dir={rtl ? "rtl" : "ltr"}>
      <Alert data-testid="layout-alert">
        <svg data-testid="layout-icon" xmlns="http://www.w3.org/2000/svg" width="24" height="24"
          viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"
          strokeLinecap="round" strokeLinejoin="round">
          <path d="M12 9v4m0 4h.01M10.3 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.7 3.86a2 2 0 0 0-3.4 0Z"/>
        </svg>
        <AlertTitle data-testid="layout-title">Item moved</AlertTitle>
        <AlertDescription data-testid="layout-description">You can restore the previous location.</AlertDescription>
        <AlertAction data-testid="layout-action" style={{display: hidden ? "none" : undefined}}
          {...(marked ? {} : {"data-slot": "other"})}>
          <Button size="xs" variant="outline" data-testid="layout-undo" onClick={() => setClicked(true)}>Undo</Button>
        </AlertAction>
        {custom && <div style={{display: "none"}}><span data-slot="alert-action"/></div>}
      </Alert>
    </section>
    <div style={{display: "flex", gap: 8}}>
      <Button data-testid="layout-direction" onClick={() => setRtl(!rtl)}>Direction</Button>
      <Button data-testid="layout-visibility" onClick={() => setHidden(!hidden)}>Visibility</Button>
      <Button data-testid="layout-marker" onClick={() => setMarked(!marked)}>Slot marker</Button>
      <Button data-testid="layout-custom" onClick={() => setCustom(!custom)}>Custom slot</Button>
    </div>
    <div data-testid="layout-status" role="status" style={{fontSize: 14, lineHeight: "20px"}}>
      {clicked ? "Restored" : "Ready"}
    </div>
  </main>;
}
