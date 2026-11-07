import { useState, type CSSProperties, type MouseEvent } from "react";
import { Alert, AlertDescription, AlertTitle } from "./generated/components/alert";
import { Button } from "./generated/components/button";

export function AlertProse({style, theme}: {
  style: string;
  theme: (mode: string) => CSSProperties;
}) {
  const [destructive, setDestructive] = useState(true);
  const [route, setRoute] = useState("Ready");
  const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light";
  function navigate(event: MouseEvent<HTMLAnchorElement>) {
    event.preventDefault();
    setRoute(event.currentTarget.getAttribute("href") ?? "Ready");
  }
  return <main
    className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
    style={{...theme(mode), width: 520, height: 300, padding: 24, background: "var(--background)",
      color: "var(--foreground)", display: "flex", flexDirection: "column", gap: 16}}
  >
    <Alert data-testid="rich-alert" variant={destructive ? "destructive" : "default"}>
      <AlertTitle data-testid="rich-title">
        Data source <span><a data-testid="title-link" href="#settings" onClick={navigate}>settings</a></span>
      </AlertTitle>
      <AlertDescription data-testid="rich-direct">
        <p data-testid="rich-first">Read <span><a data-testid="description-link" href="#guide" onClick={navigate}>the guide</a></span> first.</p>
        <p data-testid="rich-last">Data files are local.</p>{" "}
      </AlertDescription>
      <div><AlertDescription data-testid="rich-nested">Archive available.</AlertDescription></div>
    </Alert>
    <Button data-testid="rich-toggle" style={{alignSelf: "flex-start"}}
      onClick={() => setDestructive(!destructive)}>Toggle variant</Button>
    <div data-testid="rich-route" role="status" style={{fontSize: 14, lineHeight: "20px"}}>{route}</div>
  </main>;
}
